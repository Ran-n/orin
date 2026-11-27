// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 17:34:17.467878
//+ Revised: 	2026/11/25 19:50:52.793026
// -----------------------------------------------------------------------------

//! Text mutation never permits splitting a Unicode scalar value.

use super::{
    EditorError, TextEdit,
    history::{Edit, History, Selections},
};
use orin_project::MAX_FILE_BYTES;
use std::ops::Range;

#[derive(Clone, Debug)]
pub struct EditorBuffer {
    text: String,
    selection: Range<usize>,
    history: History,
    revision: u64,
}

impl EditorBuffer {
    pub fn new(text: String) -> Self {
        Self {
            text,
            selection: 0..0,
            history: History::default(),
            revision: 0,
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn selection(&self) -> Range<usize> {
        self.selection.clone()
    }
    pub fn revision(&self) -> u64 {
        self.revision
    }
    pub fn can_undo(&self) -> bool {
        !self.history.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.history.redo.is_empty()
    }
    pub fn break_undo_group(&mut self) {
        self.history.break_group = true;
    }

    pub fn set_selection(&mut self, selection: Range<usize>) -> Result<(), EditorError> {
        self.validate_range(&selection)?;
        self.selection = selection;
        self.break_undo_group();
        Ok(())
    }

    pub fn replace_selection(&mut self, replacement: &str) -> Result<(), EditorError> {
        self.replace(self.selection(), replacement)
    }

    pub fn replace(&mut self, range: Range<usize>, replacement: &str) -> Result<(), EditorError> {
        self.check_edit(&range, replacement.len())?;
        let cursor = range.start + replacement.len();
        if self.text[range.clone()] == *replacement {
            // Nothing to undo, but typing over a selection still ends behind what was typed.
            return self.set_selection(cursor..cursor);
        }
        let edit = Edit::new(
            range.start,
            self.text[range.clone()].into(),
            replacement.into(),
            Selections {
                before: self.selection(),
                after: cursor..cursor,
            },
        );
        self.text.replace_range(range, replacement);
        self.selection = cursor..cursor;
        self.history.push(edit);
        self.record_change("document edit applied");
        Ok(())
    }

    /// Apply one editing command as one undo step, leaving its selection. One that changes no text
    /// only selects, and what can be redone stays.
    pub fn apply(&mut self, edit: &TextEdit) -> Result<(), EditorError> {
        self.check_edit(&edit.range, edit.text.len())?;
        if self.text[edit.range.clone()] == edit.text {
            return self.set_selection(edit.selection.clone());
        }
        let changed = self.text_with(&edit.range, &edit.text);
        if !selection_fits(&changed, &edit.selection) {
            return Err(EditorError::InvalidRange);
        }
        self.break_undo_group();
        let record = self.command_record(edit);
        self.text = changed;
        self.selection = edit.selection.clone();
        self.history.push(record);
        self.break_undo_group();
        self.record_change("editing command applied");
        Ok(())
    }

    /// The undo step for `edit`: what it deleted, what it inserted, and both selections.
    fn command_record(&self, edit: &TextEdit) -> Edit {
        Edit::new(
            edit.range.start,
            self.text[edit.range.clone()].to_owned(),
            edit.text.clone(),
            Selections {
                before: self.selection(),
                after: edit.selection.clone(),
            },
        )
    }

    pub fn undo(&mut self) -> bool {
        let Some(edit) = self.history.undo.pop_back() else {
            return false;
        };
        self.text
            .replace_range(edit.start..edit.start + edit.inserted.len(), &edit.deleted);
        self.selection = edit.selections.before.clone();
        self.history.redo.push(edit);
        self.break_undo_group();
        self.record_change("document edit undone");
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(edit) = self.history.redo.pop() else {
            return false;
        };
        self.text
            .replace_range(edit.start..edit.start + edit.deleted.len(), &edit.inserted);
        self.selection = edit.selections.after.clone();
        self.history.undo.push_back(edit);
        self.break_undo_group();
        self.record_change("document edit redone");
        true
    }

    /// Reject a change whose range is invalid or whose result would exceed the file size limit.
    fn check_edit(&self, range: &Range<usize>, inserted_len: usize) -> Result<(), EditorError> {
        self.validate_range(range)?;
        if self.text.len() - range.len() + inserted_len > MAX_FILE_BYTES {
            return Err(EditorError::TooLarge);
        }
        Ok(())
    }

    fn text_with(&self, range: &Range<usize>, replacement: &str) -> String {
        let mut changed = self.text.clone();
        changed.replace_range(range.clone(), replacement);
        changed
    }

    fn record_change(&mut self, message: &'static str) {
        self.revision += 1;
        tracing::debug!(target: "orin::editor", revision = self.revision, "{}", message);
    }

    fn validate_range(&self, range: &Range<usize>) -> Result<(), EditorError> {
        if selection_fits(&self.text, range) {
            Ok(())
        } else {
            Err(EditorError::InvalidRange)
        }
    }
}

/// Whether `selection` is an ordered range on character boundaries of `text`, which no offset
/// past its end is.
fn selection_fits(text: &str, selection: &Range<usize>) -> bool {
    selection.start <= selection.end
        && text.is_char_boundary(selection.start)
        && text.is_char_boundary(selection.end)
}
