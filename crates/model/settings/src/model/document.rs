// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 16:03:26.172908
//+ Revised: 	2026/11/24 07:47:55.750395
// -----------------------------------------------------------------------------

//! What an editor group shows: its open file, how it shows it, and where the caret is. The first
//! group's are the settings' own fields (as before groups existed); Workbench's second group
//! keeps its own beside its tabs.

use super::{
    arrangement::{DocumentsState, OpenPanels},
    viewer::ViewerMode,
    workspace::WorkspaceSettings,
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// The second editor group's open file, view and caret.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct DocumentState {
    pub selected_file: Option<PathBuf>,
    #[serde(deserialize_with = "super::lenient::known")]
    pub viewer_mode: ViewerMode,
    pub editor_cursor: usize,
}

/// One group's document fields, to change in place.
pub struct DocumentMut<'a> {
    pub selected_file: &'a mut Option<PathBuf>,
    pub viewer_mode: &'a mut ViewerMode,
    pub editor_cursor: &'a mut usize,
}

impl WorkspaceSettings {
    /// What is open in the regions placed only while they have something to show. The documents
    /// region shows both editor groups' files, so either group's count, and so does a file saved
    /// open by a version without tabs.
    pub fn open_panels(&self) -> OpenPanels {
        let groups = &self.layout.workbench.groups.tabs;
        let tabbed = groups.iter().any(|tabs| !tabs.is_empty());
        OpenPanels {
            terminal: self.layout.terminal_state(),
            documents: if tabbed
                || (0..groups.len()).any(|group| self.document_file(group).is_some())
            {
                DocumentsState::Open
            } else {
                DocumentsState::Closed
            },
        }
    }

    /// Group `group`'s open file (0 is the first group, 1 the second).
    pub fn document_file(&self, group: usize) -> Option<&PathBuf> {
        match group {
            0 => self.selected_file.as_ref(),
            _ => self.layout.workbench.groups.second.selected_file.as_ref(),
        }
    }

    pub fn document_mode(&self, group: usize) -> ViewerMode {
        match group {
            0 => self.viewer_mode,
            _ => self.layout.workbench.groups.second.viewer_mode,
        }
    }

    pub fn document_cursor(&self, group: usize) -> usize {
        match group {
            0 => self.editor_cursor,
            _ => self.layout.workbench.groups.second.editor_cursor,
        }
    }

    pub fn document_mut(&mut self, group: usize) -> DocumentMut<'_> {
        match group {
            0 => DocumentMut {
                selected_file: &mut self.selected_file,
                viewer_mode: &mut self.viewer_mode,
                editor_cursor: &mut self.editor_cursor,
            },
            _ => {
                let second = &mut self.layout.workbench.groups.second;
                DocumentMut {
                    selected_file: &mut second.selected_file,
                    viewer_mode: &mut second.viewer_mode,
                    editor_cursor: &mut second.editor_cursor,
                }
            }
        }
    }
}
