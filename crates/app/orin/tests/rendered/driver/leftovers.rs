// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 16:29:26.671807
//+ Revised: 	2026/11/26 15:30:42.583744
// -----------------------------------------------------------------------------

//! A copy of Orin that updates itself starts another, which has no driver: whatever stops the test
//! must end it, or it would run on and keep the scratch folder from being deleted.

use std::{
    path::Path,
    process::Command,
    thread,
    time::{Duration, Instant},
};

use anyhow::{Result, ensure};

/// How long killed processes have to be gone.
const KILL_LIMIT: Duration = Duration::from_secs(10);

/// Process IDs running `image` (a file name), from `tasklist`.
pub fn processes(image: &str) -> Result<Vec<u32>> {
    let output = Command::new("tasklist")
        .args(["/FI", &format!("IMAGENAME eq {image}"), "/FO", "CSV", "/NH"])
        .output()?;
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.split("\",\"").nth(1)?.parse().ok())
        .collect())
}

/// A process as Windows tells it from a later one given the same ID: its ID and when it started.
#[cfg(feature = "agent-fixture")]
pub type Started = (u32, String);

/// Every process running, with its parent's ID.
#[cfg(feature = "agent-fixture")]
fn running() -> Result<Vec<(Started, u32)>> {
    const LIST: &str = "Get-CimInstance Win32_Process | ForEach-Object { \
        \"$($_.ProcessId) $($_.ParentProcessId) $($_.CreationDate.Ticks)\" }";
    let output = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", LIST])
        .output()?;
    let lines = String::from_utf8_lossy(&output.stdout).into_owned();
    let read = lines.lines().filter_map(|line| {
        let mut parts = line.split_whitespace();
        let (id, parent) = (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
        Some(((id, parts.next()?.to_owned()), parent))
    });
    let all: Vec<_> = read.collect();
    ensure!(!all.is_empty(), "Windows listed no process");
    Ok(all)
}

/// What the process `id` started, and what those started in turn.
#[cfg(feature = "agent-fixture")]
pub fn started_by(id: u32) -> Result<Vec<Started>> {
    let all = running()?;
    let (mut parents, mut found) = (vec![id], Vec::new());
    while let Some(parent) = parents.pop() {
        for (process, _) in all.iter().filter(|(_, of)| *of == parent) {
            if !found.contains(process) {
                parents.push(process.0);
                found.push(process.clone());
            }
        }
    }
    Ok(found)
}

/// Fails unless every one of `processes` ends within the time killed ones are given.
#[cfg(feature = "agent-fixture")]
pub fn ensure_ended(processes: &[Started]) -> Result<()> {
    let deadline = Instant::now() + KILL_LIMIT;
    loop {
        let all = running()?;
        let left = all
            .iter()
            .filter(|(process, _)| processes.contains(process));
        let left: Vec<u32> = left.map(|(process, _)| process.0).collect();
        if left.is_empty() {
            return Ok(());
        }
        ensure!(Instant::now() < deadline, "{left:?} still run");
        thread::sleep(Duration::from_millis(200));
    }
}

/// Every process of one image, killed when dropped. The image is a copy with a name of its own, so
/// nothing but the test runs it.
pub(super) struct Leftovers {
    image: String,
}

impl Leftovers {
    /// Those of `copy`.
    pub fn of(copy: &Path) -> Option<Self> {
        let image = copy.file_name()?.to_string_lossy().into_owned();
        Some(Self { image })
    }

    /// Kills what runs until nothing does: by image, as a test that failed early knows no process.
    fn kill(&self) -> Result<()> {
        let deadline = Instant::now() + KILL_LIMIT;
        loop {
            let running = processes(&self.image)?;
            if running.is_empty() {
                return Ok(());
            }
            ensure!(Instant::now() < deadline, "{running:?} didn't end");
            for id in running {
                Command::new("taskkill")
                    .args(["/PID", &id.to_string(), "/T", "/F"])
                    .output()?;
            }
            thread::sleep(Duration::from_millis(50));
        }
    }
}

impl Drop for Leftovers {
    fn drop(&mut self) {
        if let Err(error) = self.kill() {
            crate::rendered::note::note(&format!("{} may still run: {error:#}", self.image));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Leftovers;
    use std::{
        fs,
        path::PathBuf,
        process::{Command, Stdio},
    };

    #[test]
    fn regression_a_test_that_stops_early_leaves_no_restarted_app() {
        // Only a restarted Orin that had been found was ended: a failure before that left it
        // running, and the scratch folder with it.
        let folder = tempfile::tempdir().unwrap();
        let name = format!("orin-leftover-test-{}.exe", std::process::id());
        let copy = folder.path().join(name);
        let system = PathBuf::from(std::env::var_os("SystemRoot").unwrap());
        fs::copy(system.join("System32/ping.exe"), &copy).unwrap();
        let mut child = Command::new(&copy)
            .args(["-n", "60", "127.0.0.1"])
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let started = child.try_wait().unwrap().is_none();
        drop(Leftovers::of(&copy));
        let ended = child.try_wait().unwrap();
        if ended.is_none() {
            child.kill().unwrap();
            child.wait().unwrap();
        }
        assert!(started && ended.is_some(), "it was left running");
        folder.close().expect("nothing holds the folder");
    }
}
