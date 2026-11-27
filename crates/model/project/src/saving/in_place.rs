// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 14:07:37.997952
//+ Revised: 	2026/11/25 19:50:54.239387
// -----------------------------------------------------------------------------

//! Writing a document over itself, for a file that another can't stand for: it has several names
//! (hard links), or an owner or group the person can't give a new file.
//!
//! The trade-off: unlike a rename, this isn't one step. A crash or a power cut in the middle leaves
//! the document part new, part old. The new text is then whole in the staged copy beside it, which
//! was synced, with its name, before the first byte was written over; a write that fails while Orin
//! runs puts the old bytes back, over space the file already has. So one of the two texts is whole
//! on disk at every moment.

use super::placing::sync_directory;
use crate::{FileContent, FileVersion, ProjectError, io_error};
use std::{
    fs::{File, OpenOptions},
    io::{self, Seek, SeekFrom, Write},
    os::unix::fs::OpenOptionsExt,
    path::Path,
};
use tempfile::NamedTempFile;

/// Open the document for writing, keeping what it holds.
pub(super) fn open(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .write(true)
        // Should a FIFO have taken its place, opening it must never wait for a reader.
        .custom_flags(libc::O_NONBLOCK)
        .open(path)
}

/// Write `bytes` over `original`'s file, with `copy` holding them until that is done.
pub(super) fn write(
    copy: NamedTempFile,
    path: &Path,
    original: &FileContent,
    bytes: &[u8],
) -> Result<File, ProjectError> {
    let document = open(path).map_err(|error| io_error(path, error))?;
    if !FileVersion::capture(path, &document)?.matches(&original.version) {
        return Err(ProjectError::Conflict);
    }
    keep_name(&copy).map_err(|error| io_error(path, error))?;
    if let Err(error) = overwrite(&document, bytes) {
        restore(&document, &original.bytes(), copy);
        return Err(io_error(path, error));
    }
    Ok(document)
}

/// Sync the folder `copy` is in, so a power cut can't take its name away.
fn keep_name(copy: &NamedTempFile) -> io::Result<()> {
    match copy.path().parent() {
        Some(folder) => sync_directory(folder),
        None => Ok(()),
    }
}

/// Make `bytes` all that `document` holds. Shortened last, so no space is given up that putting
/// the old bytes back would need.
fn overwrite(mut document: &File, bytes: &[u8]) -> io::Result<()> {
    document.seek(SeekFrom::Start(0))?;
    document.write_all(bytes)?;
    document.set_len(bytes.len() as u64)?;
    document.sync_all()
}

/// Put `document`'s old bytes back after a failed write; when that fails too, `copy` is kept, so
/// the new text is on disk.
fn restore(document: &File, old: &[u8], copy: NamedTempFile) {
    let Err(error) = overwrite(document, old) else {
        tracing::warn!(target: "orin::project", "a document that could not be written was put back as it was");
        return;
    };
    tracing::error!(target: "orin::project", %error, "a document could be neither written nor put back; the new text is kept in a file beside it");
    if let Err(error) = copy.keep() {
        tracing::error!(target: "orin::project", %error, "the copy of a document's new text could not be kept");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Project;
    use std::fs;

    #[test]
    fn unit_a_longer_and_a_shorter_text_replace_the_whole_document() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("main.rs");
        fs::write(&path, "before").unwrap();
        for text in ["a longer text", "short", ""] {
            overwrite(&open(&path).unwrap(), text.as_bytes()).unwrap();
            assert_eq!(fs::read_to_string(&path).unwrap(), text);
        }
    }

    #[test]
    fn unit_a_document_replaced_meanwhile_is_not_written_over() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("main.rs");
        fs::write(&path, "before").unwrap();
        let project = Project::open(directory.path()).unwrap();
        let original = project.read_file(Path::new("main.rs")).unwrap();
        fs::write(&path, "written elsewhere").unwrap();
        let copy = NamedTempFile::new_in(directory.path()).unwrap();
        let path = project.resolve(Path::new("main.rs")).unwrap();
        let refused = write(copy, &path, &original, b"mine");
        assert!(matches!(refused, Err(ProjectError::Conflict)));
        assert_eq!(fs::read_to_string(&path).unwrap(), "written elsewhere");
    }

    #[test]
    fn unit_the_new_text_is_kept_when_the_old_one_cant_be_put_back() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("main.rs");
        fs::write(&path, "before").unwrap();
        let mut copy = NamedTempFile::new_in(directory.path()).unwrap();
        copy.write_all(b"after").unwrap();
        let kept = copy.path().to_owned();
        // Opened to read only, nothing can be written to it.
        restore(&File::open(&path).unwrap(), b"before", copy);
        assert_eq!(fs::read_to_string(kept).unwrap(), "after");
    }

    #[test]
    fn unit_the_copy_goes_once_the_old_text_is_back() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("main.rs");
        fs::write(&path, "half").unwrap();
        let copy = NamedTempFile::new_in(directory.path()).unwrap();
        restore(&open(&path).unwrap(), b"before", copy);
        assert_eq!(fs::read_to_string(&path).unwrap(), "before");
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
    }
}
