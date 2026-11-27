// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 17:34:17.630377
//+ Revised: 	2026/11/18 18:40:14.936579
// -----------------------------------------------------------------------------

//! Delta history with word-sized typing groups and bounded retained undo memory.

use std::{collections::VecDeque, ops::Range};

const MAX_HISTORY_BYTES: usize = 8 * 1024 * 1024;
const MAX_HISTORY_EDITS: usize = 10_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Group {
    Word,
    Space,
}

/// The selection before an edit, restored by undo, and after it, restored by redo.
#[derive(Clone, Debug)]
pub(super) struct Selections {
    pub before: Range<usize>,
    pub after: Range<usize>,
}

#[derive(Clone, Debug)]
pub(super) struct Edit {
    pub start: usize,
    pub deleted: String,
    pub inserted: String,
    pub selections: Selections,
    group: Option<Group>,
}

impl Edit {
    pub fn new(start: usize, deleted: String, inserted: String, selections: Selections) -> Self {
        let group = typing_group(&deleted, &inserted);
        Self {
            start,
            deleted,
            inserted,
            selections,
            group,
        }
    }

    fn can_merge(&self, next: &Self) -> bool {
        self.group.is_some()
            && self.group == next.group
            && self.start + self.inserted.len() == next.start
            && self.selections.after == next.selections.before
    }

    fn bytes(&self) -> usize {
        self.deleted.len() + self.inserted.len()
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct History {
    pub undo: VecDeque<Edit>,
    pub redo: Vec<Edit>,
    pub break_group: bool,
    bytes: usize,
}

impl History {
    pub fn push(&mut self, edit: Edit) {
        self.forget_redo();
        self.bytes += edit.bytes();
        self.append(edit);
        self.break_group = false;
        self.evict_oldest();
    }

    /// A new edit makes the undone edits unreachable.
    fn forget_redo(&mut self) {
        self.bytes -= self.redo.iter().map(Edit::bytes).sum::<usize>();
        self.redo.clear();
    }

    /// Merge into the newest undo step when the typing group continues, else start a new step.
    fn append(&mut self, edit: Edit) {
        let may_merge = !self.break_group;
        match self.undo.back_mut() {
            Some(previous) if may_merge && previous.can_merge(&edit) => {
                previous.inserted.push_str(&edit.inserted);
                previous.selections.after = edit.selections.after;
            }
            _ => self.undo.push_back(edit),
        }
    }

    /// Drop the oldest steps past the byte and count limits, always keeping the newest one.
    fn evict_oldest(&mut self) {
        while (self.bytes > MAX_HISTORY_BYTES || self.undo.len() > MAX_HISTORY_EDITS)
            && self.undo.len() > 1
        {
            if let Some(oldest) = self.undo.pop_front() {
                self.bytes -= oldest.bytes();
            }
        }
    }
}

fn typing_group(deleted: &str, inserted: &str) -> Option<Group> {
    if !deleted.is_empty() || inserted.chars().count() != 1 {
        return None;
    }
    let character = inserted.chars().next()?;
    if character.is_alphanumeric() || character == '_' {
        Some(Group::Word)
    } else if character == ' ' || character == '\t' {
        Some(Group::Space)
    } else {
        None
    }
}
