// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:51.044629
//+ Revised: 	2026/11/25 19:51:06.223681
// -----------------------------------------------------------------------------

//! Applying an editing command from `orin-editor` as one undo step, and the auto-closing pairs
//! typed characters go through in a file.

use super::{CaretEnd, TextEditor, WrapSide};
use gpui::Context;
use orin_editor::{EditorError, TextEdit, auto_close, step_over};
use std::ops::Range;

const TOO_LARGE: &str = "The edit could not be applied. Text must stay within the 1 MiB limit.";
const OUT_OF_PLACE: &str = "The edit could not be applied where the text was selected. Select it again and repeat the edit.";

/// What the person can do about a refused edit.
fn refusal(error: &EditorError) -> &'static str {
    match error {
        EditorError::TooLarge => TOO_LARGE,
        EditorError::InvalidRange | EditorError::WrongDocument => OUT_OF_PLACE,
    }
}

impl TextEditor {
    /// Log a refused edit and say so in the editor.
    pub(super) fn refuse(&mut self, error: &EditorError, cx: &mut Context<Self>) {
        tracing::warn!(target: "orin::editor", %error, "Text edit refused");
        self.error = Some(refusal(error).into());
        cx.notify();
    }

    /// Apply `edit` as one undo step. A refused edit is logged and shown, as for typing.
    pub fn apply(&mut self, edit: &TextEdit, cx: &mut Context<Self>) {
        if let Err(error) = self.buffer_mut().apply(edit) {
            return self.refuse(&error, cx);
        }
        self.anchor = edit.selection.start;
        self.caret_end = CaretEnd::End;
        self.wrap_side = WrapSide::RowEnd;
        self.goal = None;
        self.marked = None;
        self.settle_error();
        cx.notify();
    }

    /// Typed text over `range` that a pair handles: one opener or closer typed over the
    /// selection in a file. Returns whether it was handled, so the caller types it otherwise.
    pub fn type_pair(&mut self, range: &Range<usize>, typed: &str, cx: &mut Context<Self>) -> bool {
        let mut characters = typed.chars();
        let (Some(character), None) = (characters.next(), characters.next()) else {
            return false;
        };
        if !self.is_typing_over_selection(range) {
            return false;
        }
        if self.step_over_closer(range, character, cx) {
            return true;
        }
        let Some(edit) = auto_close(self.buffer().text(), range, character) else {
            return false;
        };
        self.apply(&edit, cx);
        true
    }

    /// A closer typed at the caret, where one already follows, moves the caret past it.
    fn step_over_closer(
        &mut self,
        range: &Range<usize>,
        character: char,
        cx: &mut Context<Self>,
    ) -> bool {
        if !range.is_empty() {
            return false;
        }
        let Some(after) = step_over(self.buffer().text(), range.start, character) else {
            return false;
        };
        self.anchor = after;
        self.select(after..after, cx);
        true
    }

    /// Pairs apply to plain typing in a file: not to a prompt, nor to IME composition.
    fn is_typing_over_selection(&self, range: &Range<usize>) -> bool {
        self.document().is_some() && self.marked.is_none() && *range == self.buffer().selection()
    }
}

#[cfg(test)]
mod tests {
    use super::refusal;
    use orin_editor::EditorError;

    #[test]
    fn regression_only_a_text_that_is_too_long_is_said_to_be() {
        // An edit whose place had gone said the text was over the limit.
        assert!(refusal(&EditorError::TooLarge).contains("1 MiB"));
        for error in [EditorError::InvalidRange, EditorError::WrongDocument] {
            let said = refusal(&error);
            assert!(!said.contains("1 MiB"), "{said}");
            assert!(said.contains("Select it again"), "{said}");
        }
    }
}
