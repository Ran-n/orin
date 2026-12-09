/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 17:34:18.594815
+ Revised: 	2026/12/02 16:35:25.827252
*/

//! Optimistic saves validate the original immediately before atomic replacement.
//!
//! External writers need not honor application locks. A writer racing exactly between
//! final validation and rename cannot be made transactional by portable filesystem APIs.
//!
//! Doesn't own: what makes two versions of a file the same (`version.rs`), preparing the new file
//! (`saving/staging.rs`), or putting it in place (`saving/placing.rs`, `saving/in_place.rs`).

#[cfg(unix)]
mod in_place;
mod placing;
mod staging;

use super::{FileContent, FileVersion, MAX_FILE_BYTES, Project, ProjectError, content, io_error};
use std::{fs, io, path::Path};

impl Project {
    /// Replaces an existing document only if its original identity and bytes still match. A byte
    /// order mark stays in front of the new text.
    /// Callers retain their buffer and offer reload/review when this returns Conflict.
    pub fn save_file(
        &self,
        original: &FileContent,
        replacement: &str,
    ) -> Result<FileContent, ProjectError> {
        let bytes = content::encode(original.mark, replacement);
        validate_replacement(&bytes)?;
        self.verify_original(original)?;
        let path = self.resolve(&original.relative_path)?;
        let version = self.write_replacement(original, &path, &bytes)?;
        tracing::info!(target: "orin::project", byte_len = bytes.len(), "document saved");
        Ok(FileContent {
            relative_path: original.relative_path.clone(),
            text: replacement.into(),
            mark: original.mark,
            byte_len: bytes.len(),
            version,
        })
    }

    /// Stages the replacement, re-checks the original right before it is replaced, then puts the
    /// replacement in place and syncs.
    fn write_replacement(
        &self,
        original: &FileContent,
        path: &Path,
        bytes: &[u8],
    ) -> Result<FileVersion, ProjectError> {
        let parent = path.parent().ok_or(ProjectError::InvalidPath)?;
        let staged = staging::stage(path, bytes)?;
        self.verify_original(original)?;
        let saved = placing::place(staged, path, original, bytes)?;
        // The document is on disk from here on: nothing after it may report a failed save.
        if let Err(error) = placing::sync_directory(parent) {
            tracing::warn!(target: "orin::project", %error, "a saved document's folder could not be flushed to disk");
        }
        Ok(saved_version(path, saved))
    }

    /// Removes a document only if it is still the one read as `original`.
    pub fn remove_file(&self, original: &FileContent) -> Result<(), ProjectError> {
        self.verify_original(original)?;
        let path = self.resolve(&original.relative_path)?;
        fs::remove_file(&path).map_err(|error| io_error(&path, error))?;
        tracing::info!(target: "orin::project", "document removed");
        Ok(())
    }

    fn verify_original(&self, original: &FileContent) -> Result<(), ProjectError> {
        let current = match self.read_file(&original.relative_path) {
            Err(error) if left_no_document(&error) => return Err(ProjectError::Conflict),
            result => result?,
        };
        if !current.is_same_as(original) {
            tracing::warn!(target: "orin::project", "document save refused because the disk version changed");
            return Err(ProjectError::Conflict);
        }
        Ok(())
    }
}

/// The version of the document just written, as far as it can be read: another program, such as
/// an antivirus scan, may hold the new file for a moment.
fn saved_version(path: &Path, saved: io::Result<fs::File>) -> FileVersion {
    saved
        .map_err(|error| io_error(path, error))
        .and_then(|file| FileVersion::capture(path, &file))
        .unwrap_or_else(|error| {
            tracing::warn!(target: "orin::project", %error, "a saved document could not be looked at again");
            FileVersion::unknown(path)
        })
}

/// The file is gone or no longer a readable text document, so the saved copy can't be the same.
fn left_no_document(error: &ProjectError) -> bool {
    match error {
        ProjectError::Io { source, .. } => source.kind() == std::io::ErrorKind::NotFound,
        ProjectError::OutsideRoot
        | ProjectError::Binary
        | ProjectError::Encoding
        | ProjectError::TooLarge => true,
        _ => false,
    }
}

fn validate_replacement(bytes: &[u8]) -> Result<(), ProjectError> {
    if bytes.len() > MAX_FILE_BYTES {
        return Err(ProjectError::TooLarge);
    }
    if bytes.contains(&0) {
        return Err(ProjectError::Binary);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regression_a_saved_document_that_cant_be_reopened_is_saved_and_saves_again() {
        // It was reported as a failed save, and then every save as a conflict.
        let directory = tempfile::tempdir().unwrap();
        fs::write(directory.path().join("main.rs"), "saved").unwrap();
        let project = Project::open(directory.path()).unwrap();
        let mut document = project.read_file(Path::new("main.rs")).unwrap();
        let path = project.resolve(Path::new("main.rs")).unwrap();
        document.version = saved_version(&path, Err(io::ErrorKind::PermissionDenied.into()));
        let again = project.save_file(&document, "again").unwrap();
        assert_eq!(project.read_file(Path::new("main.rs")).unwrap(), again);
        assert!(matches!(
            project.save_file(&document, "stale text"),
            Err(ProjectError::Conflict)
        ));
    }
}
