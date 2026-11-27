// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 19:20:56.730453
//+ Revised: 	2026/11/25 19:51:08.054108
// -----------------------------------------------------------------------------

//! How far each folder of the tree has been read, for a folder with nothing to show to say why.

use super::ProjectModel;
use crate::project_errors::{folder_error_message, project_error_message};
use orin_project::ProjectError;
use std::path::Path;

/// Why a folder could not be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Unreadable {
    /// In the folder's own place in the tree.
    pub(super) reason: &'static str,
    /// In the error banner.
    pub(super) banner: &'static str,
}

impl Unreadable {
    pub(super) fn of(error: &ProjectError) -> Self {
        Self {
            reason: folder_error_message(error),
            banner: project_error_message(error),
        }
    }
}

/// What is known of a folder's contents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FolderState {
    /// Its entries are in [`ProjectModel::entries`] (they may be being read again).
    Read,
    /// It is being read for the first time, or again after it could not be.
    Reading,
    /// It could not be read; the sentence says why.
    Failed(&'static str),
    /// Nothing has asked for it yet.
    Unread,
}

impl ProjectModel {
    /// How far the folder at `path` inside the project ("" is the root) has been read.
    pub fn folder_state(&self, path: &Path) -> FolderState {
        if self.entries.contains_key(path) {
            FolderState::Read
        } else if self.in_flight.is_reading(path) {
            FolderState::Reading
        } else {
            let why = self.unreadable.get(path);
            why.map_or(FolderState::Unread, |why| FolderState::Failed(why.reason))
        }
    }
}
