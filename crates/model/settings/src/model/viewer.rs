/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:48.321660
+ Revised: 	2026/12/27 03:49:34.668184
*/

//! What the Code column shows.

use crate::texts::choices as texts;
use serde::{Deserialize, Serialize};

/// What the Code column shows for the selected file.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ViewerMode {
    /// The file itself, editable.
    #[default]
    File,
    /// Working-tree changes not yet staged.
    Unstaged,
    /// Changes staged for the next commit.
    Staged,
}

impl ViewerMode {
    pub const ALL: [Self; 3] = [Self::File, Self::Unstaged, Self::Staged];

    pub fn label(self) -> &'static str {
        match self {
            Self::File => texts::viewer_file(),
            Self::Unstaged => texts::viewer_unstaged(),
            Self::Staged => texts::viewer_staged(),
        }
    }

    /// Stable identifier used by persisted files, the UI driver, and control ids.
    pub fn key(self) -> &'static str {
        match self {
            Self::File => "file",
            Self::Unstaged => "unstaged",
            Self::Staged => "staged",
        }
    }
}
