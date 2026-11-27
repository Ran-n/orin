// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 14:07:34.304518
//+ Revised: 	2026/11/25 19:50:54.350774
// -----------------------------------------------------------------------------

//! Writing the new text to a file of its own, beside the document, before anything touches it.
//!
//! Doesn't own: putting it in the document's place (`placing.rs`, `in_place.rs`).

use crate::{ProjectError, io_error};
use std::{
    fs::{self, Metadata},
    io::{self, Write},
    path::Path,
};
use tempfile::NamedTempFile;

/// The new text, on disk beside the document.
pub(super) enum Staged {
    /// The document's next file: it takes the document's name.
    Replacement(NamedTempFile),
    /// A copy to fall back on while the document's own file is written over: another file in its
    /// place would lose its other names, or its owner.
    #[cfg(unix)]
    Copy(NamedTempFile),
}

/// Write `bytes` to a new file beside the document at `path`, which the person may write.
pub(super) fn stage(path: &Path, bytes: &[u8]) -> Result<Staged, ProjectError> {
    let parent = path.parent().ok_or(ProjectError::InvalidPath)?;
    let document = writable(path).map_err(|error| io_error(path, error))?;
    let temporary = NamedTempFile::new_in(parent).map_err(|error| io_error(parent, error))?;
    fill(temporary, &document, bytes).map_err(|error| io_error(path, error))
}

/// The document's metadata; an error when the person may not write it.
fn writable(path: &Path) -> io::Result<Metadata> {
    let metadata = fs::metadata(path)?;
    if metadata.permissions().readonly() {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    // The bits say that somebody may write the file; only opening it says that this person may.
    #[cfg(unix)]
    super::in_place::open(path)?;
    Ok(metadata)
}

fn fill(mut temporary: NamedTempFile, document: &Metadata, bytes: &[u8]) -> io::Result<Staged> {
    temporary.write_all(bytes)?;
    #[cfg(unix)]
    if !can_stand_for(temporary.as_file(), document)? {
        // It stays readable by its owner alone: it never becomes the document.
        temporary.as_file().sync_all()?;
        return Ok(Staged::Copy(temporary));
    }
    temporary
        .as_file()
        .set_permissions(document.permissions())?;
    temporary.as_file().sync_all()?;
    Ok(Staged::Replacement(temporary))
}

/// Whether `file` can take the document's place without losing its other names, its owner or its
/// group, which it is given.
#[cfg(unix)]
fn can_stand_for(file: &fs::File, document: &Metadata) -> io::Result<bool> {
    use std::os::unix::fs::{MetadataExt, fchown};
    if document.nlink() > 1 {
        return Ok(false);
    }
    let own = file.metadata()?;
    if (own.uid(), own.gid()) == (document.uid(), document.gid()) {
        return Ok(true);
    }
    let given = fchown(file, Some(document.uid()), Some(document.gid()));
    if let Err(error) = &given {
        tracing::debug!(target: "orin::project", %error, "a document's owner can't be given to another file; it is written in place");
    }
    Ok(given.is_ok())
}
