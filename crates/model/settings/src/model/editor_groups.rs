// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 16:03:26.307828
//+ Revised: 	2026/11/18 13:03:56.484905
// -----------------------------------------------------------------------------

//! Moving tabs between Workbench's editor groups: splitting moves the first group's open tab
//! into a new group, closing a tab opens its neighbour, and a group left without tabs closes.

use super::{
    document::DocumentState,
    viewer::ViewerMode,
    workbench::{EditorGroups, SplitDirection},
    workspace::WorkspaceSettings,
};
use std::path::{Path, PathBuf};

impl EditorGroups {
    /// The group files open in and editor actions act on: the focused one while split.
    pub fn active_group(&self) -> usize {
        if self.split.is_some() {
            self.focused.min(1)
        } else {
            0
        }
    }
}

/// The tab after `path` in `tabs`, or else the one before it.
fn neighbour(tabs: &[PathBuf], path: &Path) -> Option<PathBuf> {
    let position = tabs.iter().position(|tab| tab == path)?;
    tabs.get(position + 1)
        .or_else(|| position.checked_sub(1).and_then(|before| tabs.get(before)))
        .cloned()
}

impl WorkspaceSettings {
    /// Close every open file and tab: they belonged to the folder that was open.
    pub fn forget_open_files(&mut self) {
        self.show_in_group(0, None);
        self.layout.workbench.groups = EditorGroups::default();
    }

    /// Move the first group's open tab into a new group beside it or under it. False when the
    /// editor is already split or no file is open.
    pub fn split_editor(&mut self, direction: SplitDirection) -> bool {
        let Some(path) = self
            .selected_file
            .clone()
            .filter(|_| self.layout.workbench.groups.split.is_none())
        else {
            return false;
        };
        let moved = DocumentState {
            selected_file: Some(path.clone()),
            viewer_mode: self.viewer_mode,
            editor_cursor: self.editor_cursor,
        };
        let next = self.move_tab_to_new_group(&path, direction, moved);
        self.show_in_group(0, next);
        true
    }

    /// Record the split with `path` alone in the new second group; returns the neighbour the
    /// first group should show instead.
    fn move_tab_to_new_group(
        &mut self,
        path: &Path,
        direction: SplitDirection,
        moved: DocumentState,
    ) -> Option<PathBuf> {
        let groups = &mut self.layout.workbench.groups;
        let next = neighbour(&groups.tabs[0], path);
        groups.tabs[0].retain(|tab| tab != path);
        groups.tabs[1] = vec![path.to_owned()];
        groups.split = Some(direction);
        groups.second = moved;
        groups.focused = 1;
        next
    }

    /// Close `path`'s tab in `group`. The open one gives way to its neighbour; a group left with
    /// no tabs closes (the first takes the second's). False when `group` has no such tab.
    pub fn close_editor_tab(&mut self, group: usize, path: &Path) -> bool {
        let tabs = &self.layout.workbench.groups.tabs[group];
        if !tabs.iter().any(|tab| tab == path) {
            return false;
        }
        let next = neighbour(tabs, path);
        self.layout.workbench.groups.tabs[group].retain(|tab| tab != path);
        if self.document_file(group).map(PathBuf::as_path) == Some(path) {
            self.show_in_group(group, next);
        }
        if self.layout.workbench.groups.tabs[group].is_empty() {
            self.close_group(group);
        }
        true
    }

    /// Show `path` (or nothing) in `group`, as the file itself from its top.
    fn show_in_group(&mut self, group: usize, path: Option<PathBuf>) {
        let document = self.document_mut(group);
        *document.selected_file = path;
        *document.viewer_mode = ViewerMode::File;
        *document.editor_cursor = 0;
    }

    /// Close an empty group while split: the second goes; the first takes the second's tabs.
    fn close_group(&mut self, group: usize) {
        let groups = &mut self.layout.workbench.groups;
        if groups.split.take().is_none() {
            return;
        }
        groups.focused = 0;
        let second = std::mem::take(&mut groups.second);
        let tabs = std::mem::take(&mut groups.tabs[1]);
        if group == 0 {
            groups.tabs[0] = tabs;
            self.selected_file = second.selected_file;
            self.viewer_mode = second.viewer_mode;
            self.editor_cursor = second.editor_cursor;
        }
    }
}
