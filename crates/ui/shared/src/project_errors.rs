// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 12:23:28.963089
//+ Revised: 	2026/11/26 06:19:33.532000
// -----------------------------------------------------------------------------

//! What each project error means for the person using Orin, in one place for every view.

use orin_process::outcome;
use orin_project::ProjectError;
use std::{io::ErrorKind, path::Path};

/// The work's result, or an error about `path` when the work panicked: whoever waits for the answer
/// gets one either way.
pub fn answered<T>(
    what: &'static str,
    path: &Path,
    work: impl FnOnce() -> Result<T, ProjectError>,
) -> Result<T, ProjectError> {
    outcome(what, work).unwrap_or_else(|panicked| {
        Err(ProjectError::Io {
            path: path.to_owned(),
            source: std::io::Error::other(panicked),
        })
    })
}

/// Shown whether a save or the file watcher notices the external change first, so the
/// developer always reads the same explanation.
pub const EXTERNAL_CHANGE: &str = "This file changed outside the editor. Your unsaved edits are preserved; reload to review the disk version before saving.";

const TOO_LARGE: &str = "This file is larger than the 1 MiB viewing limit. Open a smaller file.";
const BINARY: &str = "This is a binary file. The code viewer shows text files.";
const ENCODING: &str = "This file is not UTF-8 text and cannot be displayed here.";
const OUTSIDE_PROJECT: &str =
    "This path is outside the open project. Choose a file inside the project folder.";
const NOT_DIRECTORY: &str = "Choose a project folder rather than a file.";
const GIT: &str = "The Git diff could not be read. Check that this folder is a Git repository and Git is installed.";
const SUBMODULE: &str = "This file belongs to a Git submodule, which keeps its own changes. Open the submodule's folder as a project to see them.";
const FOLDER_NOT_FILE: &str = "This is a folder, not a file. Open its files from Files.";
const CHANGING: &str =
    "This file was changing while Orin read it. Select it again once it settles.";
const IO: &str = "This file or folder could not be read. Check that it still exists and is accessible, then refresh.";

const SAVE_TOO_LARGE: &str =
    "The file was not saved: its text is larger than the 1 MiB limit. Shorten it and save again.";
const SAVE_OUTSIDE_PROJECT: &str = "The file was not saved: its path now leads outside the open project. Your edits are kept in the editor.";
const SAVE_IO: &str = "The file was not saved. Check that its folder still exists and that you may write to it, then save again. Your edits are kept in the editor.";

const FOLDER: &str = "This folder couldn't be read.";
const FOLDER_DENIED: &str = "You don't have permission to read this folder.";
const FOLDER_OUTSIDE: &str = "This folder leads outside the project.";

/// Why a folder in the tree shows nothing, in the folder's own place.
pub fn folder_error_message(error: &ProjectError) -> &'static str {
    match error {
        ProjectError::InvalidPath | ProjectError::OutsideRoot => FOLDER_OUTSIDE,
        ProjectError::Io { source, .. } if source.kind() == ErrorKind::PermissionDenied => {
            FOLDER_DENIED
        }
        _ => FOLDER,
    }
}

/// The sentence the error banner shows when a file could not be saved. [`project_error_message`]
/// is worded for reading one.
pub fn save_error_message(error: &ProjectError) -> &'static str {
    match error {
        ProjectError::Conflict => EXTERNAL_CHANGE,
        ProjectError::TooLarge => SAVE_TOO_LARGE,
        ProjectError::InvalidPath | ProjectError::OutsideRoot => SAVE_OUTSIDE_PROJECT,
        ProjectError::Binary
        | ProjectError::Encoding
        | ProjectError::NotDirectory
        | ProjectError::Submodule
        | ProjectError::Git(_)
        | ProjectError::Io { .. } => SAVE_IO,
    }
}

/// The sentence the error banner shows for `error`.
pub fn project_error_message(error: &ProjectError) -> &'static str {
    match error {
        ProjectError::TooLarge => TOO_LARGE,
        ProjectError::Binary => BINARY,
        ProjectError::Encoding => ENCODING,
        ProjectError::InvalidPath | ProjectError::OutsideRoot => OUTSIDE_PROJECT,
        ProjectError::NotDirectory => NOT_DIRECTORY,
        ProjectError::Submodule => SUBMODULE,
        ProjectError::Git(_) => GIT,
        // Only a read that saw the file change under it; a save's conflict has its own message.
        ProjectError::Conflict => CHANGING,
        ProjectError::Io { source, .. } if source.kind() == ErrorKind::IsADirectory => {
            FOLDER_NOT_FILE
        }
        ProjectError::Io { .. } => IO,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regression_a_failed_save_never_reads_as_a_failed_read() {
        // A read-only file said it "could not be read", and an over-long one to open a smaller one.
        let io = ProjectError::Io {
            path: "a.rs".into(),
            source: std::io::ErrorKind::PermissionDenied.into(),
        };
        for error in [io, ProjectError::TooLarge, ProjectError::OutsideRoot] {
            let said = save_error_message(&error);
            assert!(said.contains("not saved"), "{said}");
            assert_ne!(said, project_error_message(&error));
        }
        assert_eq!(save_error_message(&ProjectError::Conflict), EXTERNAL_CHANGE);
    }

    #[test]
    fn regression_a_file_changing_while_read_says_so_and_not_that_edits_are_kept() {
        // Opening a file being written said "Your unsaved edits are preserved", with none made.
        let said = project_error_message(&ProjectError::Conflict);
        assert_ne!(said, EXTERNAL_CHANGE);
        assert!(said.contains("while Orin read it"), "{said}");
    }

    #[test]
    fn regression_a_folder_opened_as_a_file_says_it_is_a_folder() {
        // A link to a folder asked for a refresh, which never helps.
        let error = ProjectError::Io {
            path: "tests".into(),
            source: ErrorKind::IsADirectory.into(),
        };
        assert!(project_error_message(&error).contains("is a folder"));
    }
}
