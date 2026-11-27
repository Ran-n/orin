// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/26 20:44:12.940715
//+ Revised: 	2026/11/26 22:18:26.047428
// -----------------------------------------------------------------------------

//! A change on disk under unsaved edits: said once, again when another message took its banner,
//! and kept until the disk's text is taken (a reload, a save) or the editor goes.

use super::ConflictOver;
use crate::{
    code_view::CodeView, editor::TextEditor, project_model::EXTERNAL_CHANGE, shared::SharedAccess,
};
use gpui::{App, Context, Entity};
use orin_project::FileContent;

impl CodeView {
    /// The file holds `file` on disk, under unsaved edits: keep them and say so. Every change in the
    /// folder finds it again, so the banner says so only when the text is new.
    pub(crate) fn mark_conflict(&mut self, file: FileContent, cx: &mut Context<Self>) {
        let Some(editor) = self.editor.clone() else {
            return;
        };
        let known = match &self.showing.conflict {
            Some(said) => (said.mark, &said.text) == (file.mark, &file.text),
            // A save that was refused for it said so.
            None => editor.read(cx).disk.conflict(),
        };
        self.showing.conflict = Some(file);
        editor.update(cx, |editor, cx| {
            editor.disk = editor.disk.with_conflict();
            cx.notify();
        });
        // Said again when another message took its place in the banner.
        let displaced = self.banner_ours(cx) && self.take_displaced(EXTERNAL_CHANGE, cx);
        if !known || displaced {
            self.fail(EXTERNAL_CHANGE, cx);
        }
    }

    /// The banner is empty or says only what this view said of its file, so a conflict may take
    /// it back. Another part's message, such as a held quit's offer, stays until it is over.
    pub(crate) fn banner_ours(&self, cx: &App) -> bool {
        let Some(shown) = self.error(cx) else {
            return true;
        };
        let unreadable = self.showing.unreadable.as_ref();
        self.showing.failed_save == Some(shown)
            || unreadable.is_some_and(|(_, message)| *message == shown)
            || self.shows_failure(shown)
    }

    /// The editor holds unsaved edits under a change on disk.
    pub(crate) fn holds_conflict(&self, cx: &App) -> bool {
        let editor = self.editor.as_ref();
        editor.is_some_and(|editor| editor.read(cx).disk.conflict())
    }

    /// The edits were undone back to the file's text: a failed save of them, or a change refused
    /// for them, is no news. A change on disk they stood in the way of stays said, for a reload to
    /// take in: taking it now would drop what can be redone.
    pub(crate) fn edits_undone(&mut self, editor: &Entity<TextEditor>, cx: &mut Context<Self>) {
        let view = editor.read(cx);
        if view.dirty() || view.saving {
            return;
        }
        self.edits_settled(cx);
    }

    /// The edits were saved, undone or replaced by the disk's text: a failed save of them is no
    /// news any more, nor a change refused for them once no edits or save are left.
    pub(crate) fn edits_settled(&mut self, cx: &mut Context<Self>) {
        self.refusals_over(cx);
        self.save_failure_over(cx);
    }

    /// The last save's failure is no news any more: the banner stops saying it.
    fn save_failure_over(&mut self, cx: &mut Context<Self>) {
        if let Some(message) = self.showing.failed_save.take() {
            self.clear_error_saying(message, cx);
        }
    }

    /// Say again that the file changed under unsaved edits, when another message took its banner.
    pub(crate) fn conflict_displaced(&mut self, cx: &mut Context<Self>) {
        let free = self.holds_conflict(cx) && self.banner_ours(cx);
        if free && self.take_displaced(EXTERNAL_CHANGE, cx) {
            self.fail(EXTERNAL_CHANGE, cx);
        }
    }

    /// Say again that the file changed under unsaved edits, when it did and the banner is free for
    /// it; another part's message waits for the next check to say it.
    pub fn repeat_conflict(&mut self, cx: &mut Context<Self>) {
        if self.holds_conflict(cx) && self.banner_ours(cx) {
            self.fail(EXTERNAL_CHANGE, cx);
        }
    }

    /// Nothing is in conflict with the file on disk any more: the banner stops saying so.
    /// The file on disk matches the editor's: no conflict is left, and with no unsaved edits no
    /// reload to ask again for either.
    pub(crate) fn took_disk_text(&mut self, cx: &mut Context<Self>) {
        self.conflict_over(cx);
        let edited = self
            .editor
            .as_ref()
            .is_some_and(|editor| editor.read(cx).dirty());
        if !edited {
            self.refusals_over(cx);
        }
    }

    /// Let the editor go, and the conflict it held with it.
    pub(crate) fn drop_editor(&mut self, cx: &mut Context<Self>) {
        self.conflict_over(cx);
        self.editor = None;
    }

    pub(crate) fn conflict_over(&mut self, cx: &mut Context<Self>) {
        let said = self.showing.conflict.take().is_some();
        let editor = self.editor.clone();
        let marked = editor.filter(|editor| editor.read(cx).disk.conflict());
        if said || marked.is_some() {
            self.conflict_banner_over(cx);
        }
        if let Some(editor) = marked {
            editor.update(cx, |editor, cx| {
                editor.disk = editor.disk.without_conflict();
                cx.notify();
            });
        }
    }

    /// The banner stops saying the file changed under unsaved edits, if it does, and the other
    /// group hears that it may say its own again.
    pub(crate) fn conflict_banner_over(&mut self, cx: &mut Context<Self>) {
        if self.error(cx) == Some(EXTERNAL_CHANGE) {
            self.clear_error(cx);
            cx.emit(ConflictOver);
        }
    }
}
