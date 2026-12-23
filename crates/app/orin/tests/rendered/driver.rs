/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 15:13:22.631944
+ Revised: 	2026/12/09 22:59:55.476790
*/

//! One running Orin under test: starting it, sending it commands, reading its state and quitting it.
//! Mouse and keyboard messages are posted by `window.rs`; the replies are read by `protocol.rs`.

use std::{
    io::Write,
    path::{Path, PathBuf},
    process::{Child, ChildStdin},
    sync::mpsc::Receiver,
    thread,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use tempfile::TempDir;

use super::privacy;
use super::window::AppWindow;

mod actions;
mod leftovers;
mod restart;
mod scroll;
mod start;

/// For the budgets that wait otherwise than the default: the streaming one longer, opening a file
/// with a finer poll.
pub use actions::Wait;
#[cfg(feature = "agent-fixture")]
pub(crate) use actions::center_of;
use leftovers::Leftovers;
pub use leftovers::processes;
#[cfg(feature = "agent-fixture")]
pub use leftovers::{Started, ensure_ended, started_by};

pub struct AppDriver {
    child: Child,
    input: ChildStdin,
    responses: Receiver<Value>,
    sequence: u64,
    /// What a copy of Orin may have started. Before the scratch folder, as fields are dropped in
    /// order, and after the app itself, which is closed first and may start one as it quits.
    _leftovers: Option<Leftovers>,
    scratch: TempDir,
    pub window: AppWindow,
}

impl AppDriver {
    pub fn fixture_file(&self, relative: &str) -> PathBuf {
        self.scratch.path().join("fixture").join(relative)
    }

    pub fn child_id(&self) -> u32 {
        self.child.id()
    }

    pub fn scratch(&self) -> &Path {
        self.scratch.path()
    }

    /// Wait for the app to exit on its own (after an update restart, for example).
    pub fn wait_exit(&mut self, within: Duration) -> Result<std::process::ExitStatus> {
        let deadline = Instant::now() + within;
        loop {
            if let Some(status) = self.child.try_wait()? {
                return Ok(status);
            }
            if Instant::now() >= deadline {
                bail!("native app did not exit: {}", self.logs());
            }
            thread::sleep(Duration::from_millis(50));
        }
    }

    /// Errors once the app has exited. A measurement taken after that would read frozen CPU times
    /// as idle, so the budget tests check this after they sample.
    pub fn ensure_running(&mut self) -> Result<()> {
        if let Some(status) = self.child.try_wait()? {
            bail!(
                "native app exited with {status} during the measurement: {}",
                self.logs()
            );
        }
        Ok(())
    }

    pub fn request(&mut self, mut command: Value) -> Result<Value> {
        self.sequence += 1;
        command["id"] = json!(self.sequence);
        writeln!(self.input, "{command}")?;
        self.input.flush()?;
        let response = self
            .responses
            .recv_timeout(Duration::from_secs(15))
            .with_context(|| format!("no answer to {command} within 15 s: {}", self.logs()))?;
        ensure!(
            response["id"] == self.sequence,
            "driver response ID mismatch: {response}"
        );
        ensure!(
            response["ok"] == true,
            "driver rejected command: {response}"
        );
        Ok(response)
    }

    /// What the app shows. Refused when it names whoever runs the tests, so no capture of it
    /// can end up in a baseline or the README.
    pub fn state(&mut self) -> Result<Value> {
        let state = self.request(json!({"command": "state"}))?["state"].take();
        if !self.window.live.get() {
            privacy::assert_nothing_personal(&state)?;
        }
        Ok(state)
    }

    /// For a live session on the tester's own agent account, whose replies can name them (Claude
    /// Code's `/compact` summary names its transcript in their home folder): the state is no
    /// longer checked for their name, and the window refuses every capture instead.
    #[cfg(feature = "agent-fixture")]
    pub fn go_live(&mut self) {
        self.window.live.set(true);
    }

    pub fn resize(&mut self, width: u32, height: u32) -> Result<()> {
        self.request(json!({"command": "resize", "width": width, "height": height}))?;
        thread::sleep(Duration::from_millis(300));
        Ok(())
    }

    pub fn shutdown(&mut self) -> Result<()> {
        self.request(json!({"command": "quit"}))?;
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if let Some(status) = self.child.try_wait()? {
                ensure!(
                    status.success(),
                    "native app exited with {status}: {}",
                    self.logs()
                );
                return Ok(());
            }
            if Instant::now() >= deadline {
                bail!("native app did not shut down cleanly: {}", self.logs());
            }
            thread::sleep(Duration::from_millis(50));
        }
    }
}

impl Drop for AppDriver {
    fn drop(&mut self) {
        if self.child.try_wait().ok().flatten().is_some() {
            return;
        }
        let quit = json!({"id": self.sequence + 1, "command": "quit"});
        noted("asking Orin to quit", writeln!(self.input, "{quit}"));
        noted("asking Orin to quit", self.input.flush());
        self.window.close();
        let deadline = Instant::now() + Duration::from_secs(5);
        while self.child.try_wait().ok().flatten().is_none() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(50));
        }
        if self.child.try_wait().ok().flatten().is_none() {
            noted("stopping Orin", self.child.kill());
        }
        noted("waiting for Orin to end", self.child.wait());
    }
}

/// Say what a step of the teardown couldn't do: a test that ends can't fail on it any more, and
/// an Orin left running would otherwise go unmentioned.
pub(crate) fn noted<T, E: std::fmt::Display>(what: &str, result: Result<T, E>) {
    if let Err(error) = result {
        crate::rendered::note::note(&format!("{what} failed: {error}"));
    }
}
