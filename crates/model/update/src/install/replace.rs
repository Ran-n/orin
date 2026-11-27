// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 13:56:39.343697
//+ Revised: 	2026/11/25 19:50:56.874001
// -----------------------------------------------------------------------------

//! Putting the new executable in the old one's place.
//!
//! On Windows a running `.exe` can't be overwritten: `self_replace` moves the old one aside and
//! deletes it once Orin exits. Elsewhere the new one is made beside the old one and renamed over it.
//! Undoing a failure is `swap`'s.

use std::{io, path::Path};

/// Put a copy of `new` in the place of the running `executable`.
#[cfg(windows)]
pub(super) fn replace(new: &Path, _executable: &Path) -> io::Result<()> {
    self_replace::self_replace(new)
}

/// Put a copy of `new` in the place of the running `executable`. Not with `self_replace`, which
/// looks the executable up itself and reads a relative symlink from the wrong folder.
#[cfg(not(windows))]
pub(super) fn replace(new: &Path, executable: &Path) -> io::Result<()> {
    rename_over(new, executable)
}

/// Copied beside `executable` first: `new` may be on another disk, which a rename can't cross.
#[cfg(any(not(windows), test))]
fn rename_over(new: &Path, executable: &Path) -> io::Result<()> {
    use super::leftovers::REPLACE_PREFIX;
    use std::fs::{self, File};

    let folder = executable
        .parent()
        .ok_or_else(|| io::Error::other("it is in no folder"))?;
    let stem = executable.file_stem().unwrap_or_default().to_string_lossy();
    let mut staged = tempfile::Builder::new()
        .prefix(&format!(".{stem}.{REPLACE_PREFIX}"))
        .tempfile_in(folder)?;
    io::copy(&mut File::open(new)?, &mut staged)?;
    fs::set_permissions(staged.path(), fs::metadata(executable)?.permissions())?;
    staged.as_file().sync_all()?;
    staged.persist(executable)?;
    Ok(())
}

#[cfg(test)]
mod tests;
