// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:49:43.270777
//+ Revised: 	2026/11/25 19:50:56.819268
// -----------------------------------------------------------------------------

//! Deleting what an interrupted update left behind: partial downloads, the swap's backup, and the
//! files replacing it works with.
//!
//! Only files that carry these names and are older than any update can run are touched; the files
//! of an update in progress in another window are not.

use super::swap::BACKUP_MARK;
use crate::download::{MAX_DOWNLOAD_TIME, PREFIX};
use std::{
    fs::DirEntry,
    io,
    path::Path,
    time::{Duration, SystemTime},
};

/// A download younger than this may be one another Orin window is still making: a download is
/// given up on after `MAX_DOWNLOAD_TIME` and installed at once, so only an older file is a
/// leftover.
pub const LEFTOVER_AGE: Duration = Duration::from_secs(MAX_DOWNLOAD_TIME.as_secs() + 10 * 60);

/// What `self_replace` ends its files with on Windows, after `.<executable>.` and 32 letters.
const REPLACE_SUFFIXES: [&str; 3] = [".__relocated__.exe", ".__temp__.exe", ".__selfdelete__.exe"];
const REPLACE_LETTERS: usize = 32;
/// What `replace` names its file on Unix after `.<executable>.`, as `self_replace` did before it;
/// six characters follow.
pub(super) const REPLACE_PREFIX: &str = "__temp__";
const REPLACE_PREFIX_LETTERS: usize = 6;

/// Delete downloads a crashed run left in `dir`; other files there are kept, and so is a
/// download young enough to still be in progress in another Orin window. One file that can't
/// be deleted (still open elsewhere, say) is logged and skipped, so it doesn't keep the rest.
pub fn clean_leftovers(dir: &Path) -> io::Result<usize> {
    clean_leftovers_older_than(dir, LEFTOVER_AGE)
}

fn clean_leftovers_older_than(dir: &Path, minimum: Duration) -> io::Result<usize> {
    let swept = sweep(dir, minimum, |name| name.starts_with(PREFIX))?;
    for error in &swept.failed {
        tracing::warn!(target: "orin::update", %error, "A leftover update download could not be deleted");
    }
    Ok(swept.removed)
}

/// Delete what replacing `executable` left beside it and in the temporary folder.
pub fn clean_replacements(executable: &Path) -> io::Result<usize> {
    let temporary = std::env::temp_dir();
    let mut removed = 0;
    for folder in executable.parent().into_iter().chain([&*temporary]) {
        removed += clean_replacements_in(folder, executable, LEFTOVER_AGE)?;
    }
    Ok(removed)
}

fn clean_replacements_in(folder: &Path, executable: &Path, minimum: Duration) -> io::Result<usize> {
    let stem = executable.file_stem().unwrap_or_default().to_string_lossy();
    let swept = sweep(folder, minimum, |name| is_replacement(name, &stem))?;
    for error in &swept.failed {
        // Right after an update the previous version may still be closing, and Windows keeps a
        // running program's file; `self_replace` deletes that one at its exit.
        tracing::info!(target: "orin::update", %error, "A file of an earlier update is still in use; a later start tries again");
    }
    Ok(swept.removed)
}

/// Whether `name` is a file that replacing the executable called `stem` works with.
fn is_replacement(name: &str, stem: &str) -> bool {
    if let Some(rest) = name.strip_prefix(stem) {
        return rest.starts_with(BACKUP_MARK);
    }
    name.strip_prefix('.')
        .and_then(|rest| rest.strip_prefix(stem))
        .and_then(|rest| rest.strip_prefix('.'))
        .is_some_and(|rest| is_windows_working_file(rest) || is_unix_working_file(rest))
}

fn is_windows_working_file(rest: &str) -> bool {
    REPLACE_SUFFIXES
        .iter()
        .filter_map(|suffix| rest.strip_suffix(suffix))
        .any(|letters| {
            letters.len() == REPLACE_LETTERS && letters.bytes().all(|b| b.is_ascii_lowercase())
        })
}

fn is_unix_working_file(rest: &str) -> bool {
    rest.strip_prefix(REPLACE_PREFIX).is_some_and(|letters| {
        letters.len() == REPLACE_PREFIX_LETTERS
            && letters.bytes().all(|b| b.is_ascii_alphanumeric())
    })
}

/// What a sweep of a folder did.
struct Swept {
    removed: usize,
    failed: Vec<io::Error>,
}

/// Delete the files in `folder` whose name `matches` and that are at least `minimum` old.
fn sweep(folder: &Path, minimum: Duration, matches: impl Fn(&str) -> bool) -> io::Result<Swept> {
    let mut swept = Swept {
        removed: 0,
        failed: Vec::new(),
    };
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(swept),
        Err(error) => return Err(error),
    };
    for entry in entries {
        let removed = entry.and_then(|entry| {
            let wanted = matches(&entry.file_name().to_string_lossy());
            Ok(wanted && remove_old(&entry, minimum)?)
        });
        match removed {
            Ok(removed) => swept.removed += usize::from(removed),
            Err(error) => swept.failed.push(error),
        }
    }
    Ok(swept)
}

/// Delete `entry` when it is a file at least `minimum` old; `true` when it was deleted.
fn remove_old(entry: &DirEntry, minimum: Duration) -> io::Result<bool> {
    let old = entry.file_type()?.is_file() && age(entry)? >= minimum;
    if old {
        std::fs::remove_file(entry.path())?;
    }
    Ok(old)
}

/// How long ago `entry` was created; where the file system doesn't record that, last written.
/// A time in the future (the clock was set back) counts as just now.
fn age(entry: &DirEntry) -> io::Result<Duration> {
    let metadata = entry.metadata()?;
    let since = metadata.created().or_else(|_| metadata.modified())?;
    Ok(SystemTime::now()
        .duration_since(since)
        .unwrap_or(Duration::ZERO))
}

#[cfg(test)]
mod tests;
