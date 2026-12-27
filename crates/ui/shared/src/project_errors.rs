/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 12:23:28.963089
+ Revised: 	2026/12/27 03:40:27.170375
*/

//! What each project error means for the person using Orin, in one place for every view.

use crate::{sentence::Sentence, texts::errors as texts};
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
pub const EXTERNAL_CHANGE: Sentence = Sentence(texts::external_change);

/// Why a folder in the tree shows nothing, in the folder's own place.
pub fn folder_error(error: &ProjectError) -> Sentence {
    Sentence(match error {
        ProjectError::InvalidPath | ProjectError::OutsideRoot => texts::folder_outside,
        ProjectError::Io { source, .. } if source.kind() == ErrorKind::PermissionDenied => {
            texts::folder_denied
        }
        _ => texts::folder,
    })
}

/// The sentence the error banner shows when a file could not be saved. [`project_error`]
/// is worded for reading one.
pub fn save_error(error: &ProjectError) -> Sentence {
    Sentence(match error {
        ProjectError::Conflict => texts::external_change,
        ProjectError::TooLarge => texts::save_too_large,
        ProjectError::InvalidPath | ProjectError::OutsideRoot => texts::save_outside_project,
        ProjectError::Binary
        | ProjectError::Encoding
        | ProjectError::NotDirectory
        | ProjectError::Submodule
        | ProjectError::Git(_)
        | ProjectError::Io { .. } => texts::save_failed,
    })
}

/// The sentence the error banner shows for `error`.
pub fn project_error(error: &ProjectError) -> Sentence {
    Sentence(match error {
        ProjectError::TooLarge => texts::too_large,
        ProjectError::Binary => texts::binary,
        ProjectError::Encoding => texts::encoding,
        ProjectError::InvalidPath | ProjectError::OutsideRoot => texts::outside_project,
        ProjectError::NotDirectory => texts::not_directory,
        ProjectError::Submodule => texts::submodule,
        ProjectError::Git(_) => texts::git,
        // Only a read that saw the file change under it; a save's conflict has its own message.
        ProjectError::Conflict => texts::changing,
        ProjectError::Io { source, .. } if source.kind() == ErrorKind::IsADirectory => {
            texts::folder_not_file
        }
        ProjectError::Io { .. } => texts::unreadable,
    })
}

/// The words of [`project_error`] in the language in use.
pub fn project_error_message(error: &ProjectError) -> &'static str {
    project_error(error).text()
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
            let said = save_error(&error).text();
            assert!(said.contains("not saved"), "{said}");
            assert_ne!(said, project_error_message(&error));
        }
        assert_eq!(save_error(&ProjectError::Conflict), EXTERNAL_CHANGE);
    }

    #[test]
    fn regression_a_file_changing_while_read_says_so_and_not_that_edits_are_kept() {
        // Opening a file being written said "Your unsaved edits are preserved", with none made.
        let said = project_error_message(&ProjectError::Conflict);
        assert_ne!(said, EXTERNAL_CHANGE.text());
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
