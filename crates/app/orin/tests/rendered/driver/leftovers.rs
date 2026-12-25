/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/25 16:29:26.671807
+ Revised: 	2026/12/24 15:27:16.195564
*/

//! A copy of Orin that updates itself starts another, which has no driver: whatever stops the test
//! must end it, or it would run on and keep the scratch folder from being deleted.

use std::{
    path::Path,
    process::Command,
    thread,
    time::{Duration, Instant},
};

#[cfg(feature = "agent-fixture")]
use anyhow::{Context, bail};
use anyhow::{Result, ensure};

/// How long killed processes have to be gone.
const KILL_LIMIT: Duration = Duration::from_secs(10);

/// Process IDs running `image` (a file name), from `ps`: one that has ended but wasn't waited for
/// yet doesn't run.
#[cfg(unix)]
pub fn processes(image: &str) -> Result<Vec<u32>> {
    let output = Command::new("ps")
        .args(["-axo", "pid=,stat=,args="])
        .output()?;
    let lines = String::from_utf8_lossy(&output.stdout).into_owned();
    let running = lines.lines().filter_map(|line| {
        let mut parts = line.split_whitespace();
        let (id, state, program) = (parts.next()?, parts.next()?, parts.next()?);
        let name = Path::new(program).file_name()?;
        (name == image && !state.starts_with('Z')).then(|| id.parse().ok())?
    });
    Ok(running.collect())
}

/// Process IDs running `image` (a file name), from `tasklist`.
#[cfg(windows)]
pub fn processes(image: &str) -> Result<Vec<u32>> {
    let output = Command::new("tasklist")
        .args(["/FI", &format!("IMAGENAME eq {image}"), "/FO", "CSV", "/NH"])
        .output()?;
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.split("\",\"").nth(1)?.parse().ok())
        .collect())
}

/// A process as the system tells it from a later one given the same ID: its ID and when it started.
#[cfg(feature = "agent-fixture")]
pub type Started = (u32, String);

/// Every process running, with its parent's ID.
#[cfg(all(unix, feature = "agent-fixture"))]
fn running() -> Result<Vec<(Started, u32)>> {
    let output = Command::new("ps")
        .args(["-axo", "pid=,ppid=,stat=,lstart="])
        .output()?;
    let lines = String::from_utf8_lossy(&output.stdout).into_owned();
    let read = lines.lines().filter_map(|line| {
        let mut parts = line.split_whitespace();
        let (id, parent) = (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
        let ended = parts.next()?.starts_with('Z');
        let started: Vec<_> = parts.collect();
        (!ended).then(|| ((id, started.join(" ")), parent))
    });
    let all: Vec<_> = read.collect();
    ensure!(!all.is_empty(), "ps listed no process");
    Ok(all)
}

/// Every process running, with its parent's ID.
#[cfg(all(windows, feature = "agent-fixture"))]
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

/// Whether `process` started before `parent`, whose number an earlier process had: Windows goes on
/// naming a parent that has ended, and gives its number to another.
#[cfg(all(windows, feature = "agent-fixture"))]
fn is_older(process: &Started, parent: &Started) -> bool {
    let ticks = |of: &Started| of.1.parse::<u64>().ok();
    ticks(process) < ticks(parent)
}

/// Elsewhere a process whose parent ends is given another at once.
#[cfg(all(unix, feature = "agent-fixture"))]
fn is_older(_: &Started, _: &Started) -> bool {
    false
}

/// What `id` runs, for a failure's message.
#[cfg(feature = "agent-fixture")]
fn described(id: u32) -> String {
    #[cfg(windows)]
    let told = Command::new("tasklist")
        .args(["/FI", &format!("PID eq {id}"), "/FO", "CSV", "/NH"])
        .output();
    #[cfg(unix)]
    let told = Command::new("ps")
        .args(["-o", "pid=,stat=,args=", "-p", &id.to_string()])
        .output();
    match told {
        Ok(output) => String::from_utf8_lossy(&output.stdout).trim().to_owned(),
        Err(error) => format!("{id} ({error})"),
    }
}

/// What the process `id` started, and what those started in turn.
#[cfg(feature = "agent-fixture")]
pub fn started_by(id: u32) -> Result<Vec<Started>> {
    let all = running()?;
    let first = all.iter().map(|(process, _)| process).find(|of| of.0 == id);
    let first = first.with_context(|| format!("process {id} isn't running"))?;
    let (mut parents, mut found) = (vec![first.clone()], Vec::new());
    while let Some(parent) = parents.pop() {
        for (process, _) in all.iter().filter(|(_, of)| *of == parent.0) {
            if !found.contains(process) && !is_older(process, &parent) {
                parents.push(process.clone());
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
        if Instant::now() >= deadline {
            let named: Vec<_> = left.iter().map(|id| described(*id)).collect();
            bail!("still running: {}", named.join("; "));
        }
        thread::sleep(Duration::from_millis(200));
    }
}

#[cfg(windows)]
fn end_now(id: u32) -> Result<()> {
    Command::new("taskkill")
        .args(["/PID", &id.to_string(), "/T", "/F"])
        .output()?;
    Ok(())
}

#[cfg(unix)]
fn end_now(id: u32) -> Result<()> {
    Command::new("kill")
        .args(["-KILL", &id.to_string()])
        .output()?;
    Ok(())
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
                end_now(id)?;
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

#[cfg(all(test, windows))]
mod tests {
    use super::Leftovers;
    #[cfg(feature = "agent-fixture")]
    use super::is_older;
    use std::{
        fs,
        path::PathBuf,
        process::{Command, Stdio},
    };

    #[cfg(feature = "agent-fixture")]
    #[test]
    fn regression_a_program_older_than_its_parents_number_isnt_its_child() {
        // A launcher from the day before was taken for an agent Orin had left running.
        let launcher = (17_292, "639021201410000000".to_owned());
        let orin = (17_268, "639022033310000000".to_owned());
        assert!(is_older(&launcher, &orin));
        assert!(!is_older(&orin, &launcher));
    }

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
