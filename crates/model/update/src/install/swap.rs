// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:49:42.573782
//+ Revised: 	2026/11/25 19:50:56.930489
// -----------------------------------------------------------------------------

//! Putting the verified download in the running executable's place without ever leaving no
//! executable there.
//!
//! The replacing itself is `replace`'s, passed in as a port so tests can fail it. On Windows it
//! moves the running `.exe` away and has it deleted at exit before it copies the new one in, so
//! a full disk or a blocked helper process half-way would leave nothing to start. The backup made
//! here first is what is put back then. Deleting what a killed run left is `leftovers`'.

use crate::release::UpdateError;
use std::{
    fs::{self, File},
    io,
    path::Path,
};
use tempfile::NamedTempFile;

/// What a backup's name carries after the executable's, so leftovers can be told from anything
/// else.
pub(super) const BACKUP_MARK: &str = ".orin-update-backup-";

/// Have `replace` put `new` at `executable`. When that fails and nothing is left at `executable`,
/// the version that was there is put back.
pub(super) fn swap(
    new: &Path,
    executable: &Path,
    replace: impl FnOnce(&Path) -> io::Result<()>,
) -> Result<(), UpdateError> {
    let backup = back_up(executable).map_err(|error| {
        tracing::error!(target: "orin::update", %error, "The running binary could not be backed up");
        refused(executable, error.to_string())
    })?;
    match replace(new).and_then(|()| present(executable)) {
        Ok(()) => {
            discard(backup);
            Ok(())
        }
        Err(error) => {
            tracing::error!(target: "orin::update", %error, "Update could not replace the running binary");
            Err(refused(executable, put_back(backup, executable, &error)))
        }
    }
}

/// Make and drop a new file in `executable`'s folder, the way a swap would.
pub(super) fn check_folder(executable: &Path) -> Result<(), UpdateError> {
    beside(executable)
        .and_then(NamedTempFile::close)
        .map_err(|error| {
            tracing::error!(target: "orin::update", %error, "The folder of the running binary can't be written to");
            refused(executable, error.to_string())
        })
}

fn refused(executable: &Path, reason: String) -> UpdateError {
    UpdateError::Replace {
        path: executable.display().to_string(),
        reason,
    }
}

/// A copy of `executable` beside it, on the disk before anything is moved. Copied byte by byte
/// rather than with `fs::copy`, which may carry over the original's creation time, and the
/// leftover clean-up goes by age.
fn back_up(executable: &Path) -> io::Result<NamedTempFile> {
    let mut backup = beside(executable)?;
    let mut running = File::open(executable)?;
    io::copy(&mut running, &mut backup)?;
    fs::set_permissions(backup.path(), running.metadata()?.permissions())?;
    backup.as_file().sync_all()?;
    Ok(backup)
}

/// A new, empty file in `executable`'s folder, under a backup's name.
fn beside(executable: &Path) -> io::Result<NamedTempFile> {
    let folder = executable
        .parent()
        .ok_or_else(|| io::Error::other("it is in no folder"))?;
    let stem = executable.file_stem().unwrap_or_default().to_string_lossy();
    let extension = executable
        .extension()
        .map(|extension| format!(".{}", extension.to_string_lossy()))
        .unwrap_or_default();
    tempfile::Builder::new()
        .prefix(&format!("{stem}{BACKUP_MARK}"))
        .suffix(&extension)
        .tempfile_in(folder)
}

/// The executable must be there afterwards: a virus scanner may have taken the new file away.
fn present(executable: &Path) -> io::Result<()> {
    let is_file = fs::metadata(executable)?.is_file();
    is_file
        .then_some(())
        .ok_or_else(|| io::Error::other("the new version isn't there"))
}

fn discard(backup: NamedTempFile) {
    if let Err(error) = backup.close() {
        tracing::warn!(target: "orin::update", %error, "The backup of the previous version could not be deleted");
    }
}

/// Puts the previous version back when `executable` is gone, and says why the update failed.
fn put_back(backup: NamedTempFile, executable: &Path, error: &io::Error) -> String {
    if executable.exists() {
        discard(backup);
        return error.to_string();
    }
    match backup.persist(executable) {
        Ok(_) => {
            tracing::info!(target: "orin::update", "The previous version was put back");
            error.to_string()
        }
        Err(failed) => keep(failed, error),
    }
}

/// The previous version couldn't be put back either: keep the copy, and say where it is.
fn keep(failed: tempfile::PersistError, error: &io::Error) -> String {
    tracing::error!(target: "orin::update", error = %failed.error, "The previous version could not be put back");
    match failed.file.keep() {
        Ok((_, path)) => format!("{error}; a copy of it is at {}", path.display()),
        Err(lost) => {
            tracing::error!(target: "orin::update", error = %lost.error, "The copy of the previous version could not be kept");
            error.to_string()
        }
    }
}

#[cfg(test)]
mod tests;
