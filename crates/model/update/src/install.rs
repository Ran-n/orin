// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/12 22:43:38.076712
//+ Revised: 	2026/11/25 19:50:56.598041
// -----------------------------------------------------------------------------

//! Swapping a verified download in for the running binary, starting it afterwards, and tidying up
//! what an interrupted update left.
//!
//! Verifying the download is `download`'s; deciding when to restart is the interface's.

mod leftovers;
mod replace;
mod swap;

pub use leftovers::{LEFTOVER_AGE, clean_leftovers, clean_replacements};

use super::release::UpdateError;
use std::{
    ffi::OsString,
    io,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use tempfile::NamedTempFile;

/// Replace the running executable with `file` and return the path to start it from.
///
/// The path is read before the swap, because afterwards the running image may report the name it
/// was moved to.
pub fn install(file: NamedTempFile) -> Result<PathBuf, UpdateError> {
    let executable = running_executable()?;
    make_startable(file.path())?;
    swap::swap(file.path(), &executable, |new| {
        replace::replace(new, &executable)
    })?;
    tracing::info!(target: "orin::update", "Update installed");
    Ok(executable)
}

/// Whether `executable` could be replaced, asked before downloading for it: a new file is made beside
/// it and dropped. A mounted disk image or another user's folder refuses that.
pub fn check_replaceable(executable: &Path) -> Result<(), UpdateError> {
    swap::check_folder(executable)
}

/// The file this process was started from, when it is still there to be replaced. On Linux another
/// window's update or the installer swaps the file away, and this process can't replace it again.
/// A start through a symlink names the file itself: the link stays where its owner put it.
pub fn running_executable() -> Result<PathBuf, UpdateError> {
    still_there(std::env::current_exe().map_err(not_found)?)
}

fn still_there(executable: PathBuf) -> Result<PathBuf, UpdateError> {
    if executable.is_file() {
        return resolved(executable);
    }
    tracing::warn!(target: "orin::update", "The running binary was replaced or moved since it started");
    Err(UpdateError::ReplacedMeanwhile)
}

/// macOS reports the path Orin was started by, which may be a link in a folder nobody may write to.
#[cfg(unix)]
fn resolved(executable: PathBuf) -> Result<PathBuf, UpdateError> {
    executable.canonicalize().map_err(not_found)
}

/// Windows names the program's own file, and a canonical path there has a form other programs refuse.
#[cfg(not(unix))]
fn resolved(executable: PathBuf) -> Result<PathBuf, UpdateError> {
    Ok(executable)
}

fn not_found(error: io::Error) -> UpdateError {
    UpdateError::Io(format!(
        "Orin couldn't find its own file ({})",
        error.kind()
    ))
}

#[cfg(unix)]
fn make_startable(file: &Path) -> Result<(), UpdateError> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o755)).map_err(|error| {
        UpdateError::Io(format!(
            "the download couldn't be made startable ({})",
            error.kind()
        ))
    })
}

#[cfg(not(unix))]
fn make_startable(_file: &Path) -> Result<(), UpdateError> {
    Ok(())
}

/// Names the process a new version waits for. This Orin passes it to whatever newer version it
/// installs, so every later one has to understand it.
pub const AFTER_OPTION: &str = "--after";

/// How to start the new version after quitting: the same project and settings file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Relaunch {
    pub executable: PathBuf,
    pub project: Option<PathBuf>,
    pub settings: Option<PathBuf>,
    /// Kept under the UI test driver, so a restarted test window never takes focus or checks
    /// for updates on its own.
    pub test_driver: bool,
    /// The Orin being replaced: the new one reads the settings once this process has ended.
    pub replaces: u32,
}

impl Relaunch {
    /// The arguments that reopen the same project with the same settings file, once the replaced
    /// Orin has ended.
    pub fn arguments(&self) -> Vec<OsString> {
        let mut arguments = Vec::new();
        if let Some(project) = &self.project {
            arguments.push("--project".into());
            arguments.push(project.as_os_str().to_owned());
        }
        if let Some(settings) = &self.settings {
            arguments.push("--settings".into());
            arguments.push(settings.as_os_str().to_owned());
        }
        if self.test_driver {
            arguments.push("--test-driver".into());
        }
        arguments.push(AFTER_OPTION.into());
        arguments.push(self.replaces.to_string().into());
        arguments
    }
}

/// Start the new version detached, so closing this Orin, or the terminal it was started in, doesn't
/// take it along.
pub fn relaunch(relaunch: &Relaunch) -> io::Result<()> {
    detached(relaunch).spawn().map(drop)
}

fn detached(relaunch: &Relaunch) -> Command {
    let mut command = Command::new(&relaunch.executable);
    command
        .args(relaunch.arguments())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        command.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }
    // A terminal that closes ends the group in its foreground; this one stays in the background.
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    command
}

/// Where downloads wait until they are installed: `<cache>/updates`. Debug builds honour
/// `ORIN_UPDATE_DIR`, so tests never write to the real cache.
pub fn download_dir() -> Option<PathBuf> {
    if cfg!(debug_assertions)
        && let Some(dir) = std::env::var_os("ORIN_UPDATE_DIR")
    {
        return Some(PathBuf::from(dir));
    }
    directories::ProjectDirs::from("com", "Breren", "Orin")
        .map(|dirs| dirs.cache_dir().join("updates"))
}

#[cfg(test)]
mod tests;
