// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 12:23:28.561213
//+ Revised: 	2026/11/26 22:18:25.854947
// -----------------------------------------------------------------------------

//! Opening, closing and reloading the file, with stale-response protection. Reading and saving
//! happen in `file_io`; how the file is shown happens in `viewer`.

use super::CodeView;
use crate::shared::SharedAccess;
use gpui::{App, Context};
use orin_settings::{RegionId, ViewerMode};
use std::path::{Path, PathBuf};

pub(super) const SELECT_REFUSED: &str =
    "Save the edited file or reload it to discard changes before opening another file.";
const CLOSE_REFUSED: &str =
    "Save the edited file or reload it to discard changes before closing it.";

impl CodeView {
    /// Open `path` in a tab of its own, beside whichever listing it was opened from.
    pub fn select_file(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if self.edits(&path, cx) {
            self.return_to_editor(cx);
            return;
        }
        if self.refuse_while_editing(SELECT_REFUSED, cx) {
            return;
        }
        self.add_selected_file(path, cx);
        self.show_region(RegionId::Documents, cx);
        // A late check of the file left answers nothing about this one.
        self.showing.document_generation += 1;
        self.drop_editor(cx);
        self.diff.reset_scroll();
        self.load_selected_file(cx);
        self.changed(cx);
    }

    /// Whether `path` is open in the editor already.
    fn edits(&self, path: &Path, cx: &App) -> bool {
        let open = self.open_file(cx).is_some_and(|open| open == path);
        open && self.editor.is_some()
    }

    /// Show the editor that is open already: reading its file again would lose the cursor and what
    /// can be undone.
    fn return_to_editor(&mut self, cx: &mut Context<Self>) {
        let group = self.showing.group;
        self.edit_settings(cx, |settings| {
            settings.layout.workbench.groups.focused = group
        });
        self.show_region(RegionId::Documents, cx);
        self.set_viewer_mode(ViewerMode::File, cx);
        self.changed(cx);
    }

    /// Put `path` among this group's tabs and make it the group's file, shown as the file.
    fn add_selected_file(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let group = self.showing.group;
        self.edit_settings(cx, |settings| {
            let tabs = &mut settings.layout.workbench.groups.tabs[group];
            if !tabs.contains(&path) {
                tabs.push(path.clone());
            }
            settings.layout.workbench.groups.focused = group;
            let document = settings.document_mut(group);
            *document.selected_file = Some(path);
            *document.viewer_mode = ViewerMode::File;
            *document.editor_cursor = 0;
        });
    }

    /// Say why a change is refused while the open file has unsaved edits or a save in flight;
    /// `true` when it was refused, so the caller stops.
    fn refuse_while_editing(&mut self, reason: &'static str, cx: &mut Context<Self>) -> bool {
        if !self.editor_busy(cx) {
            return false;
        }
        self.say_own_refusal(reason, cx);
        cx.notify();
        true
    }

    /// Close the open file, as closing its editor tab does; refused while it has unsaved edits or a
    /// save is on its way.
    pub fn close_file(&mut self, cx: &mut Context<Self>) {
        if self.refuse_while_editing(CLOSE_REFUSED, cx) {
            return;
        }
        if !self.clear_selected_file(cx) {
            return;
        }
        // What the banner said of the file goes with it.
        self.own_messages_over(cx);
        self.showing.shown = None;
        self.showing.file_generation += 1;
        self.showing.document_generation += 1;
        self.drop_editor(cx);
        self.diff.reset_scroll();
        tracing::info!(target: "orin::desktop", "file closed");
        self.changed(cx);
    }

    /// Forget this group's file and its cursor; `true` when there was a file to forget.
    fn clear_selected_file(&mut self, cx: &mut Context<Self>) -> bool {
        let mut shared = self.shared.as_mut(cx);
        let document = shared.settings.document_mut(self.showing.group);
        let closed = document.selected_file.take().is_some();
        if closed {
            *document.editor_cursor = 0;
            *document.viewer_mode = ViewerMode::File;
        }
        closed
    }

    /// Reload the open file from disk. Unsaved edits are not dropped: the disk text comes in as one
    /// undo step, so Ctrl+Z brings them back.
    pub fn reload_editor(&mut self, cx: &mut Context<Self>) {
        if self.saving(cx) {
            return;
        }
        // Shown as the file again, and remembered so.
        let group = self.showing.group;
        self.edit_settings(cx, |settings| {
            *settings.document_mut(group).viewer_mode = ViewerMode::File
        });
        // What the view said of reading the file goes once the disk's text is on its way, not
        // before: a refused reload leaves it. A conflict stays said until that text is
        // taken, as a failed read would leave it standing. What others said stays.
        let started = if self.editor.is_none() {
            self.load_selected_file(cx)
        } else {
            self.request_reload(cx)
        };
        if started && !self.holds_conflict(cx) {
            self.own_messages_over(cx);
        }
    }

    /// What this view said of reading its file is over: why it can't be read, a refusal. A failed
    /// save stays until the edits are saved or the disk's text is taken.
    pub(super) fn own_messages_over(&mut self, cx: &mut Context<Self>) {
        if let Some((_, message)) = self.showing.unreadable.take() {
            self.clear_error_saying(message, cx);
        }
        self.failure_over(cx);
        self.refusals_over(cx);
    }

    /// Refuse a change with `message`, kept as this view's own so only it takes the words back.
    pub(super) fn say_own_refusal(&mut self, message: &'static str, cx: &mut Context<Self>) {
        self.showing.refused = Some(message);
        self.fail(message, cx);
    }

    /// The unsaved edits or the save that held a change back are gone: saying so is no news any
    /// more. While either is still there, the refusal stays.
    pub(crate) fn refusals_over(&mut self, cx: &mut Context<Self>) {
        if self.editor_busy(cx) {
            return;
        }
        if let Some(message) = self.showing.refused.take() {
            self.clear_error_saying(message, cx);
        }
    }
}
