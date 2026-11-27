// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 13:03:16.527192
//+ Revised: 	2026/11/24 07:47:59.116971
// -----------------------------------------------------------------------------

//! The editor's groups: one, or two side by side or stacked, and the files open in each.

use crate::model::document::DocumentState;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// How the second editor group sits beside the first.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SplitDirection {
    Right,
    Down,
}

/// The editor's one or two groups and the files open in each. Only file tabs are kept across
/// a restart, since agent sessions aren't.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct EditorGroups {
    #[serde(deserialize_with = "crate::model::lenient::known_or_none")]
    pub split: Option<SplitDirection>,
    pub tabs: [Vec<PathBuf>; 2],
    /// The second group's open file; the first group's are the settings' own fields.
    pub second: DocumentState,
    /// The group the editor actions (Save, the … menu) act on.
    pub focused: usize,
}
