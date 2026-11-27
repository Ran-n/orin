// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:44.898413
//+ Revised: 	2026/11/24 11:25:44.898413
// -----------------------------------------------------------------------------

//! Where the files of the open folder were last scrolled, kept for the newest few of them.
//!
//! Doesn't own: the tree's own position or the open folders (`workspace.rs`).

use super::{newest::NewestLimit, workspace::WorkspaceSettings};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Most files whose place is remembered. Past it the file scrolled longest ago is forgotten.
pub const MAX_SCROLLED_FILES: usize = 200;
/// The most bytes their paths take together, so they can never fill the settings file.
const MAX_SCROLLED_BYTES: usize = 128 * 1_024;

/// A file and the first line of it on screen: a line rather than a distance, so it is the same
/// place in another font or window size.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct ScrolledFile {
    /// Relative to the open folder.
    pub path: PathBuf,
    /// Counted from 0.
    pub line: usize,
}

/// Forgets the oldest files (the front of the list) past [`MAX_SCROLLED_FILES`] or
/// [`MAX_SCROLLED_BYTES`].
pub(super) fn limit_scrolled(files: &mut Vec<ScrolledFile>) {
    let limit = NewestLimit {
        count: MAX_SCROLLED_FILES,
        bytes: MAX_SCROLLED_BYTES,
    };
    limit.apply(files, |file| file.path.as_os_str().len());
}

impl WorkspaceSettings {
    /// The first line `path` was last shown from, when that is remembered.
    pub fn scroll_line(&self, path: &Path) -> Option<usize> {
        let file = self.scroll_lines.iter().find(|file| file.path == path)?;
        Some(file.line)
    }

    /// Remember that `path` is shown from `line`, as the newest of the files.
    pub fn remember_scroll(&mut self, path: &Path, line: usize) {
        self.scroll_lines.retain(|file| file.path != path);
        self.scroll_lines.push(ScrolledFile {
            path: path.to_owned(),
            line,
        });
        limit_scrolled(&mut self.scroll_lines);
    }

    /// Forget what belonged to the folder that was open: its files and tabs, the folders open in
    /// its tree, and where both were scrolled.
    pub fn forget_folder(&mut self) {
        self.forget_open_files();
        self.expanded_folders.clear();
        self.scroll_lines.clear();
        self.tree_row = 0;
    }
}
