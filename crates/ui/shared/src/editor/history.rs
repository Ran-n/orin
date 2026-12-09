/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 22:27:51.508258
+ Revised: 	2026/12/02 16:35:30.525170
*/

//! Undo, redo, setting the selection, and taking a save's acknowledgement.

use super::{CaretEnd, DiskState, TextEditor, TextValue, WrapSide, reload::adopt_disk};
use gpui::Context;
use orin_project::FileContent;
use std::ops::Range;

impl TextEditor {
    /// A masked field keeps no history: undoing would put back bullets without their text.
    pub fn undo(&mut self, cx: &mut Context<Self>) {
        if self.is_masked() {
            return;
        }
        self.buffer_mut().undo();
        self.follow_history(cx);
    }
    pub fn redo(&mut self, cx: &mut Context<Self>) {
        if self.is_masked() {
            return;
        }
        self.buffer_mut().redo();
        self.follow_history(cx);
    }

    /// Take the selection the step restored: a Shift move extends it from its start, and the
    /// caret is at its end, whatever was selected before.
    fn follow_history(&mut self, cx: &mut Context<Self>) {
        self.anchor = self.buffer().selection().start;
        self.caret_end = CaretEnd::End;
        self.wrap_side = WrapSide::RowEnd;
        self.goal = None;
        self.marked = None;
        cx.notify();
    }

    pub fn select(&mut self, range: Range<usize>, cx: &mut Context<Self>) {
        if let Err(error) = self.buffer_mut().set_selection(range) {
            tracing::warn!(%error, "Text selection refused");
        }
        self.caret_end = CaretEnd::End;
        self.wrap_side = WrapSide::RowEnd;
        self.goal = None;
        cx.notify();
    }
    pub fn accept_saved(&mut self, file: FileContent, cx: &mut Context<Self>) {
        self.saving = false;
        if let TextValue::Document(document) = &mut self.value
            && let Err(error) = document.accept_saved(file)
        {
            tracing::error!(%error, "Save acknowledgement refused");
            self.disk = self.disk.with_divergence();
            self.error = Some(DIVERGED.into());
        }
        self.disk = self.disk.without_conflict();
        cx.notify();
    }

    /// The file was written again as it was: the edits are of that version now. The text stays as
    /// it was read or saved, since the same bytes can be read otherwise (a typed byte order mark).
    pub fn accept_rewritten(&mut self, file: FileContent, cx: &mut Context<Self>) {
        let TextValue::Document(document) = &mut self.value else {
            return;
        };
        let mut original = document.original().clone();
        original.version = file.version;
        if let Err(error) = document.accept_saved(original) {
            tracing::error!(target: "orin::editor", %error, "Rewritten file refused");
        }
        cx.notify();
    }

    /// Reload the file from disk over the edits: they stay one undo step away. The selection stays
    /// on its text and the view where it is. A refused reload keeps the edits and says so.
    pub fn reload_from_disk(&mut self, file: FileContent, cx: &mut Context<Self>) {
        let caret_was_shown = self.shown_caret == Some(self.caret());
        let adopted = match &mut self.value {
            TextValue::Document(document) => adopt_disk(document, file),
            TextValue::Prompt(_) => return,
        };
        if let Err(error) = adopted {
            tracing::error!(target: "orin::editor", %error, "Reload from disk refused");
            self.error = Some(RELOAD_REFUSED.into());
            cx.notify();
            return;
        }
        self.follow_reload(caret_was_shown.then(|| self.caret()));
        self.disk = DiskState::InSync;
        self.error = None;
        cx.notify();
    }

    /// Take the selection the reload moved. A caret that was in view, now at `shown`, moved with
    /// its text: the view is not scrolled to it.
    fn follow_reload(&mut self, shown: Option<usize>) {
        let selection = self.buffer().selection();
        self.anchor = match self.caret_end {
            CaretEnd::Start => selection.end,
            CaretEnd::End => selection.start,
        };
        self.shown_caret = shown.or(self.shown_caret);
        self.wrap_side = WrapSide::RowEnd;
        self.goal = None;
        self.marked = None;
    }
}

const DIVERGED: &str =
    "The saved file did not match the open document. Reload it before editing further.";
const RELOAD_REFUSED: &str =
    "The file could not be reloaded over your edits. They are still here; save them or try again.";
