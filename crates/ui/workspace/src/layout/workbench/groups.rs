// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 16:03:25.313822
//+ Revised: 	2026/11/25 19:51:10.617407
// -----------------------------------------------------------------------------

//! Workbench's editor groups: Split right (Ctrl+\) and Split down move the open tab into a second
//! group (at most two); closing a group's last tab closes the group. Which tab goes where is the
//! settings' to decide; this refuses while a file has unsaved edits and shows the result.

use super::super::super::SplitEditorRight;
use crate::{
    code_view::{CodeView, Follow},
    shared::SharedAccess,
    workspace::Workspace,
};
use gpui::{App, Context, Div, Entity, Window, prelude::*};
use orin_settings::{RegionId, SplitDirection, WorkspaceSettings};
use std::path::{Path, PathBuf};

const BUSY: &str = "Save the edited file or reload it before moving it to another group.";
const MERGE_BUSY: &str =
    "Save or reload the edited file in the other group before closing this group's last tab.";

/// What came of moving tabs between the groups.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TabsMove {
    Nothing,
    Moved,
    /// Unsaved edits held an editor on its file, so the settings went back.
    Refused,
}

impl Workspace {
    pub fn editor_keys(root: Div, cx: &mut Context<Self>) -> Div {
        root.on_action(
            cx.listener(|view, _: &SplitEditorRight, window, cx| {
                view.split_shown_editor(window, cx)
            }),
        )
    }

    /// Split the editor on screen; where there is none to split, the key goes to whatever has
    /// the keyboard.
    fn split_shown_editor(&mut self, window: &Window, cx: &mut Context<Self>) {
        let possible = self.has_editor(cx) && self.can_split_editor(cx);
        if !possible || !self.file_on_screen(window, cx) {
            return cx.propagate();
        }
        self.split_editor(SplitDirection::Right, cx);
    }

    /// Splitting needs one group, with a file open, and the window not closing.
    pub fn can_split_editor(&self, cx: &App) -> bool {
        let groups = &self.settings(cx).layout.workbench.groups;
        groups.split.is_none() && self.settings(cx).selected_file.is_some() && !self.closing(cx)
    }

    /// Whether the chosen layout has editor groups.
    pub fn has_editor(&self, cx: &App) -> bool {
        self.settings(cx)
            .layout
            .arrangement()
            .regions()
            .contains(&RegionId::Editor)
    }

    /// Move the first group's open tab into a new group beside it (`Right`) or under it (`Down`).
    pub fn split_editor(&mut self, direction: SplitDirection, cx: &mut Context<Self>) {
        if !self.has_editor(cx) {
            return;
        }
        if self.code_view.read(cx).editor_busy(cx) {
            self.fail(BUSY, cx);
            return;
        }
        if self.move_tabs(|settings| settings.split_editor(direction), cx) == TabsMove::Moved {
            tracing::info!(target: "orin::desktop", ?direction, "editor split");
        }
    }

    /// Close `path`'s tab in `group`; refused while it is open with unsaved edits.
    pub fn close_editor_tab(&mut self, group: usize, path: PathBuf, cx: &mut Context<Self>) {
        let code = self.code_view_for(group).clone();
        let open = self.settings(cx).document_file(group) == Some(&path);
        if open && code.read(cx).editor_busy(cx) {
            code.update(cx, CodeView::close_file);
            return;
        }
        if self.closing_moves_edits(group, &path, cx) {
            self.fail(MERGE_BUSY, cx);
            return;
        }
        let moved = self.move_tabs(|settings| settings.close_editor_tab(group, &path), cx);
        if moved == TabsMove::Nothing && open {
            // Opened by a version without tabs: it has no tab to close, only the file.
            code.update(cx, CodeView::close_file);
        }
    }

    /// Closing the first group's last tab moves the second group's document into it, which would
    /// leave the unsaved edits behind in the group that goes.
    fn closing_moves_edits(&self, group: usize, path: &Path, cx: &App) -> bool {
        let groups = &self.settings(cx).layout.workbench.groups;
        let last = matches!(groups.tabs[0].as_slice(), [only] if only == path);
        let merges = group == 0 && groups.split.is_some() && last;
        merges && self.code_view_2.read(cx).editor_busy(cx)
    }

    /// Move tabs as `change` says and show the result. When an editor's unsaved edits hold it on
    /// its file the settings go back, so they never name a file its group doesn't show. The
    /// checks before a move refuse nearly every such one; a file open without a tab of its own
    /// passes them.
    fn move_tabs(
        &mut self,
        change: impl FnOnce(&mut WorkspaceSettings) -> bool,
        cx: &mut Context<Self>,
    ) -> TabsMove {
        let before = self.settings(cx).clone();
        if !self.edit_settings(cx, change) {
            return TabsMove::Nothing;
        }
        let shown = self.reshow_groups(cx);
        if shown == Follow::HeldByEdits {
            tracing::info!(target: "orin::desktop", "unsaved edits kept the tabs where they were");
            self.edit_settings(cx, |settings| *settings = before);
            // The group that followed goes back too; the held one kept its file all along.
            self.reshow_groups(cx);
        }
        self.changed(cx);
        match shown {
            Follow::Followed => TabsMove::Moved,
            Follow::HeldByEdits => TabsMove::Refused,
        }
    }

    /// Show what each group's settings now say; held when unsaved edits kept either as it was.
    fn reshow_groups(&mut self, cx: &mut Context<Self>) -> Follow {
        let groups = self.code_views().map(Entity::clone);
        let shown =
            groups.map(|code| code.update(cx, |code, cx| code.show_document_if_changed(cx)));
        if shown.contains(&Follow::HeldByEdits) {
            return Follow::HeldByEdits;
        }
        Follow::Followed
    }

    /// Make `group` the one files open in and editor actions act on.
    pub fn focus_group(&mut self, group: usize, cx: &mut Context<Self>) {
        if self.settings(cx).layout.workbench.groups.focused != group {
            self.edit_settings(cx, |settings| {
                settings.layout.workbench.groups.focused = group
            });
            cx.notify();
        }
    }
}
