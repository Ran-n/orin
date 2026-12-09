/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 05:32:28.878427
+ Revised: 	2026/12/02 16:35:24.472043
*/

//! The folders an Orin process keeps its own files in, one per process and named after it
//! (`orin-<pid>`), under a base folder: the sent images' in the system's temporary folder
//! (`image_store`), the chats' in Orin's data folder (`chat_store`). A start deletes those of
//! processes no longer running, as a crash leaves them, and never a running one's.

use std::{
    fs, io,
    path::{Path, PathBuf},
    time::Duration,
};

/// What every Orin process's folder starts with, before its process id.
const PREFIX: &str = "orin-";

/// The folder of `process` under `base`.
pub(crate) fn process_folder_in(base: &Path, process: u32) -> PathBuf {
    base.join(format!("{PREFIX}{process}"))
}

/// Delete `folder` and everything in it; one already gone is no error.
pub fn remove_folder(folder: &Path) -> io::Result<()> {
    match fs::remove_dir_all(folder) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

/// Delete the folders under `base` of Orin processes no longer `running`; returns how many went.
/// `kind` names them in the log ("image", "chat"). Each is logged; one that can't be deleted is
/// logged and skipped, so it doesn't keep the rest.
pub(crate) fn sweep_in(
    base: &Path,
    running: impl Fn(u32) -> bool,
    kind: &str,
) -> io::Result<usize> {
    let mut removed = 0;
    for entry in fs::read_dir(base)? {
        match entry.and_then(|entry| leftover(&entry, &running)) {
            Ok(Some(path)) => removed += usize::from(remove_leftover(&path, kind)),
            Ok(None) => {}
            Err(error) => {
                tracing::warn!(target: "orin::agents", %error, kind, "An entry could not be read while looking for an earlier Orin's folders");
            }
        }
    }
    Ok(removed)
}

/// The path of `entry` when it is the folder of an Orin process no longer `running`.
fn leftover(entry: &fs::DirEntry, running: impl Fn(u32) -> bool) -> io::Result<Option<PathBuf>> {
    let Some(process) = process_of(&entry.file_name().to_string_lossy()) else {
        return Ok(None);
    };
    let dead = entry.file_type()?.is_dir() && !running(process);
    Ok(dead.then(|| entry.path()))
}

/// Delete one leftover folder; `true` when it went.
fn remove_leftover(path: &Path, kind: &str) -> bool {
    match remove_folder(path) {
        Ok(()) => {
            tracing::info!(target: "orin::agents", path = %path.display(), kind, "Deleted the folder of an Orin that ended without quitting");
            true
        }
        Err(error) => {
            tracing::warn!(target: "orin::agents", %error, path = %path.display(), kind, "The folder of an earlier Orin could not be deleted");
            false
        }
    }
}

/// The process id in a folder name `orin-<pid>`; `None` for any other name.
pub(crate) fn process_of(name: &str) -> Option<u32> {
    let digits = name.strip_prefix(PREFIX)?;
    let all_digits = !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit());
    all_digits.then(|| digits.parse().ok()).flatten()
}

/// Whether process `id` runs; one that can't be looked up counts as running, so its folder is
/// kept rather than deleted under it.
pub(crate) fn is_running(id: u32) -> bool {
    use orin_process::ended::{Waited, wait_for_end};
    match wait_for_end(id, Duration::ZERO) {
        Ok(Waited::Ended) => false,
        Ok(Waited::StillRunning) => true,
        Err(error) => {
            tracing::debug!(target: "orin::agents", process = id, %error, "Whether an earlier Orin runs is unknown; its folder is kept");
            true
        }
    }
}

/// Make `folder` and the folders above it that are missing, readable by the current user only on
/// Linux and macOS. On Windows the user's temporary and data folders are already the user's own.
pub(crate) fn create_private(folder: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(folder)
}
