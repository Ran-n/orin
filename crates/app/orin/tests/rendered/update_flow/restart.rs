/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 20:07:35.787073
+ Revised: 	2026/12/24 23:29:35.246875
*/

//! The Orin an installed update restarts into: finding its process, how it was started, and
//! closing it again.

use super::*;
use crate::rendered::driver::processes;

/// The command line of process `id`.
#[cfg(unix)]
pub(super) fn command_line(id: u32) -> Result<String> {
    let output = Command::new("ps")
        .args(["-ww", "-o", "args=", "-p", &id.to_string()])
        .output()?;
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// The command line of process `id`.
#[cfg(windows)]
pub(super) fn command_line(id: u32) -> Result<String> {
    let output = Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            &format!("(Get-CimInstance Win32_Process -Filter 'ProcessId={id}').CommandLine"),
        ])
        .output()?;
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// Wait for the restarted Orin, check how it was started, and close it.
pub(super) fn expect_restart(scratch: &Path, copy: &Path, old: u32) -> Result<()> {
    let image = copy
        .file_name()
        .context("copy has a name")?
        .to_string_lossy()
        .into_owned();
    let id = wait_for_new_process(&image, old)?;
    let window = super::super::window::AppWindow::wait(id)?;
    let result = check_started_like(scratch, &command_line(id)?, old);
    window.close();
    wait_for_exit(&image, id).with_context(|| what_it_does(scratch, id))?;
    result
}

/// What an Orin that outstays its close is doing: its log and, on macOS, where its threads are.
fn what_it_does(scratch: &Path, id: u32) -> String {
    let log = scratch.join("logs").join("orin.log");
    let log = fs::read_to_string(log).unwrap_or_else(|error| error.to_string());
    if !cfg!(target_os = "macos") {
        return log;
    }
    let sample = Command::new("sample").args([&id.to_string(), "1"]).output();
    let sample = sample.map_or_else(
        |error| error.to_string(),
        |sample| String::from_utf8_lossy(&sample.stdout).into_owned(),
    );
    format!("{log}\n{sample}")
}

/// The first process running `image` other than `old`, once one starts.
fn wait_for_new_process(image: &str, old: u32) -> Result<u32> {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        if let Some(id) = processes(image)?.into_iter().find(|id| *id != old) {
            return Ok(id);
        }
        if Instant::now() > deadline {
            bail!("the updated Orin didn't start");
        }
        thread::sleep(Duration::from_millis(200));
    }
}

/// The restarted Orin's command line names the same project and settings file as before, and the
/// process it replaces.
fn check_started_like(scratch: &Path, line: &str, old: u32) -> Result<()> {
    let project = scratch.join("fixture");
    let settings = scratch.join("settings.json");
    ensure!(
        line.contains(&project.to_string_lossy().into_owned()),
        "same project: {line}"
    );
    ensure!(
        line.contains(&settings.to_string_lossy().into_owned()),
        "same settings: {line}"
    );
    ensure!(
        line.ends_with(&format!("--after {old}")),
        "waits for the replaced Orin: {line}"
    );
    Ok(())
}

/// Wait for the restarted Orin to end; one that outstays its close is killed with the driver. By
/// image too, as the system gives a process ID again.
fn wait_for_exit(image: &str, id: u32) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(15);
    while processes(image)?.contains(&id) {
        ensure!(Instant::now() < deadline, "the updated Orin didn't close");
        thread::sleep(Duration::from_millis(200));
    }
    Ok(())
}
