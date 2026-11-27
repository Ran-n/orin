// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/12 15:07:11.563383
//+ Revised: 	2026/11/25 19:51:00.820804
// -----------------------------------------------------------------------------

//! Bounded command output and deadlines, with owned descendants stopped on every path.

use super::{ProcessTree, cancel::Cancel, configure};
use anyhow::{Result, ensure};
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    process::{Child, Command, ExitStatus, Output, Stdio},
    thread,
    time::{Duration, Instant},
};

/// How often a running command is checked.
const POLL: Duration = Duration::from_millis(20);

/// How long a command may run, and how much each of its output streams may hold.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub timeout: Duration,
    pub bytes: u64,
}

struct Running {
    child: Child,
    tree: Option<ProcessTree>,
    reaped: bool,
}

impl Drop for Running {
    fn drop(&mut self) {
        if let Some(tree) = &self.tree
            && let Err(error) = tree.terminate()
        {
            tracing::error!(target: "orin::process", %error, "command descendants could not be stopped");
        }
        if !self.reaped {
            if let Err(error) = self.child.kill() {
                tracing::debug!(target: "orin::process", %error, "command may already have exited");
            }
            if let Err(error) = self.child.wait() {
                tracing::error!(target: "orin::process", %error, "command could not be reaped");
            }
        }
    }
}

impl Running {
    /// Start `command` writing to the two files, and take charge of everything it starts.
    fn start(command: &mut Command, stdout: &File, stderr: &File) -> Result<Self> {
        command
            .stdin(Stdio::null())
            .stdout(stdout.try_clone()?)
            .stderr(stderr.try_clone()?);
        configure(command);
        let mut running = Self {
            child: command.spawn()?,
            tree: None,
            reaped: false,
        };
        running.tree = Some(ProcessTree::attach_child(&running.child)?);
        Ok(running)
    }

    /// Wait for the command to exit, within `limits` and unless `cancel` is raised.
    fn wait(
        &mut self,
        files: (&File, &File),
        limits: Limits,
        cancel: &Cancel,
    ) -> Result<ExitStatus> {
        let started = Instant::now();
        loop {
            check_size(files.0, files.1, limits.bytes)?;
            if let Some(status) = self.child.try_wait()? {
                self.reaped = true;
                if let Some(tree) = &self.tree {
                    tree.leader_reaped();
                }
                return Ok(status);
            }
            ensure!(
                !cancel.is_cancelled(),
                "The command was stopped before it finished."
            );
            ensure!(
                started.elapsed() < limits.timeout,
                "The command took too long to finish."
            );
            thread::sleep(POLL);
        }
    }

    /// Stop what the command left running, including when it exited normally. Its own output is
    /// complete by then, so a failure here is logged rather than throwing that output away.
    fn stop_descendants(&mut self) {
        if let Some(tree) = self.tree.take()
            && let Err(error) = tree.terminate()
        {
            tracing::error!(target: "orin::process", %error, "command descendants could not be stopped");
        }
    }
}

/// Capture to anonymous temporary files: inherited output handles never keep a reader blocked.
/// `limit` applies to each stream; checked while running and again before allocating output. On a
/// pool thread the command is stopped when the pool closes ([`Cancel::current`]).
pub fn output(command: &mut Command, timeout: Duration, limit: u64) -> Result<Output> {
    let limits = Limits {
        timeout,
        bytes: limit,
    };
    output_until(command, limits, &Cancel::current())
}

/// [`output`], stopping the command and everything it started once `cancel` is raised.
pub fn output_until(command: &mut Command, limits: Limits, cancel: &Cancel) -> Result<Output> {
    let mut stdout = tempfile::tempfile()?;
    let mut stderr = tempfile::tempfile()?;
    let mut running = Running::start(command, &stdout, &stderr)?;
    let status = running.wait((&stdout, &stderr), limits, cancel)?;
    // Descendants are stopped before the final output is inspected.
    running.stop_descendants();
    check_size(&stdout, &stderr, limits.bytes)?;
    Ok(Output {
        status,
        stdout: read(&mut stdout, limits.bytes)?,
        stderr: read(&mut stderr, limits.bytes)?,
    })
}

fn check_size(stdout: &File, stderr: &File, limit: u64) -> Result<()> {
    ensure!(
        stdout.metadata()?.len() <= limit && stderr.metadata()?.len() <= limit,
        "The command produced too much output."
    );
    Ok(())
}

fn read(file: &mut File, limit: u64) -> Result<Vec<u8>> {
    file.seek(SeekFrom::Start(0))?;
    let mut bytes = Vec::new();
    file.take(limit.saturating_add(1)).read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() as u64 <= limit,
        "The command produced too much output."
    );
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shell(script: &str) -> Command {
        #[cfg(windows)]
        {
            let mut command = Command::new(super::super::launch::shell_program());
            command.args(["/D", "/C", script]);
            command
        }
        #[cfg(unix)]
        {
            let mut command = Command::new("/bin/sh");
            command.args(["-c", script]);
            command
        }
    }

    #[test]
    fn integration_capture_retains_output_and_exit_status() {
        #[cfg(windows)]
        let script = "echo captured & echo diagnostic 1>&2 & exit 7";
        #[cfg(unix)]
        let script = "echo captured; echo diagnostic 1>&2; exit 7";
        let output = output(&mut shell(script), Duration::from_secs(5), 1024).unwrap();
        assert_eq!(output.status.code(), Some(7));
        assert!(String::from_utf8_lossy(&output.stdout).contains("captured"));
        assert!(String::from_utf8_lossy(&output.stderr).contains("diagnostic"));
    }

    #[test]
    fn integration_capture_rejects_excess_output_and_spawn_failure() {
        assert!(
            output(&mut shell("echo excessive"), Duration::from_secs(5), 2)
                .unwrap_err()
                .to_string()
                .contains("too much output")
        );
        let directory = tempfile::tempdir().unwrap();
        assert!(
            output(
                &mut Command::new(directory.path().join("missing")),
                Duration::from_secs(5),
                1024
            )
            .is_err()
        );
    }

    #[test]
    fn integration_capture_deadline_terminates_the_owned_command() {
        #[cfg(windows)]
        let script = "ping.exe -n 10 127.0.0.1 >nul";
        #[cfg(unix)]
        let script = "sleep 10";
        let started = Instant::now();
        let error = output(&mut shell(script), Duration::from_millis(100), 1024).unwrap_err();
        assert!(error.to_string().contains("too long"));
        assert!(started.elapsed() < Duration::from_secs(3));
    }
}
