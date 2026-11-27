// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 14:07:32.449604
//+ Revised: 	2026/11/26 06:01:28.322577
// -----------------------------------------------------------------------------

//! Putting a staged file in the place of the document, in one step the system makes whole.
//!
//! Doesn't own: preparing the staged file (`staging.rs`), or the one document that can't be
//! replaced by another file (`in_place.rs`).

use super::staging::Staged;
use crate::{FileContent, ProjectError, io_error};
use std::{fs, io, path::Path};
use tempfile::NamedTempFile;

/// Put `staged`, which holds `bytes`, in the place of `original`.
#[cfg(unix)]
pub(super) fn place(
    staged: Staged,
    path: &Path,
    original: &FileContent,
    bytes: &[u8],
) -> Result<io::Result<fs::File>, ProjectError> {
    match staged {
        Staged::Replacement(temporary) => persist(temporary, path),
        Staged::Copy(copy) => super::in_place::write(copy, path, original, bytes).map(Ok),
    }
}

/// Put `staged` in the place of the document at `path`.
#[cfg(not(unix))]
pub(super) fn place(
    staged: Staged,
    path: &Path,
    _: &FileContent,
    _: &[u8],
) -> Result<io::Result<fs::File>, ProjectError> {
    let Staged::Replacement(temporary) = staged;
    persist(temporary, path)
}

#[cfg(unix)]
pub(super) fn sync_directory(path: &Path) -> io::Result<()> {
    fs::File::open(path)?.sync_all()
}

/// Windows has no way to flush a folder; its replacement call already is the durable step.
#[cfg(not(unix))]
pub(super) fn sync_directory(_: &Path) -> io::Result<()> {
    Ok(())
}

/// Put the replacement in place: an error when it wasn't, else the saved file as it opens again.
#[cfg(not(windows))]
fn persist(temporary: NamedTempFile, path: &Path) -> Result<io::Result<fs::File>, ProjectError> {
    temporary
        .persist(path)
        .map(Ok)
        .map_err(|error| io_error(path, error.error))
}

/// Put the replacement in place: an error when it wasn't, else the saved file as it opens again.
#[cfg(windows)]
fn persist(temporary: NamedTempFile, path: &Path) -> Result<io::Result<fs::File>, ProjectError> {
    persist_with(temporary, path, replace_file_once)
}

/// [`persist`] with the system's replace call given, so a test can make it fail half way.
#[cfg(windows)]
fn persist_with(
    temporary: NamedTempFile,
    path: &Path,
    replace: impl Fn(&[u16], &[u16]) -> io::Result<()>,
) -> Result<io::Result<fs::File>, ProjectError> {
    let temporary_path = temporary.into_temp_path();
    let wide_source = wide_nul_terminated(&temporary_path);
    let wide_destination = wide_nul_terminated(path);
    match crate::sharing::retry(|| replace(&wide_destination, &wide_source)) {
        Ok(()) => {}
        Err(error) if left_replacement_behind(&error) => {
            move_into_place(temporary_path, path, &error)?
        }
        Err(error) => return Err(io_error(path, error)),
    }
    Ok(crate::sharing::retry(|| fs::File::open(path)))
}

/// The call failed after taking the document away (or aside) and left the new text under its
/// staged name: `ERROR_UNABLE_TO_MOVE_REPLACEMENT` (1176) or `_2` (1177).
#[cfg(windows)]
fn left_replacement_behind(error: &io::Error) -> bool {
    matches!(error.raw_os_error(), Some(1176 | 1177))
}

/// Finish what the replace call left half done by moving the staged file onto the document. When
/// even that fails, the staged file stays on disk and the error says where the new text is.
#[cfg(windows)]
fn move_into_place(
    staged: tempfile::TempPath,
    path: &Path,
    first: &io::Error,
) -> Result<(), ProjectError> {
    tracing::warn!(target: "orin::project", error = %first, "the document's replacement stopped half way; moving it in place");
    let result = crate::sharing::retry(|| fs::rename(&staged, path));
    if let Err(error) = result {
        let kept = staged.keep().map_err(|kept| io_error(path, kept.error))?;
        let message = format!("{error}; the new text is kept in {}", kept.display());
        return Err(io_error(path, io::Error::new(error.kind(), message)));
    }
    Ok(())
}

#[cfg(windows)]
fn wide_nul_terminated(path: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    path.as_os_str().encode_wide().chain(Some(0)).collect()
}

#[cfg(windows)]
fn replace_file_once(destination: &[u16], source: &[u16]) -> std::io::Result<()> {
    use windows_sys::Win32::Storage::FileSystem::ReplaceFileW;
    // SAFETY: both paths are live, NUL-terminated UTF-16 buffers; optional pointers are null.
    let success = unsafe {
        ReplaceFileW(
            destination.as_ptr(),
            source.as_ptr(),
            std::ptr::null(),
            0,
            std::ptr::null(),
            std::ptr::null(),
        )
    };
    if success == 0 {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(())
    }
}

#[cfg(all(test, windows))]
mod tests;
