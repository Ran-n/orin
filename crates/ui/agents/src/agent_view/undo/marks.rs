/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 04:27:13.814177
+ Revised: 	2026/12/02 16:35:29.517075
*/

//! What the developer made of each change, and what that leaves: which of the agent's edits to a
//! file still stand, and whether Reject can be offered for a change.

use super::super::AgentView;
use gpui::Context;
use orin_agents::{AgentSnapshot, AgentStatus, ToolDiff};
use orin_project::Edit;
use std::{collections::HashMap, path::Path};

pub const SHORTENED: &str =
    "This change was too long for Orin to keep whole, so it can't be undone";
pub const ONLY_REMOVED: &str = "This change only removed text, so where it was can't be found";
pub const WORKING: &str = "The agent is still working on this file";

/// Change `number` of the call `call`, as the conversation draws it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ChangeKey {
    pub call: String,
    pub number: usize,
}

impl ChangeKey {
    pub fn new(call: &str, number: usize) -> Self {
        Self {
            call: call.to_owned(),
            number,
        }
    }
}

/// What the developer made of one change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mark {
    Accepted,
    /// Undone on disk.
    Rejected,
    /// Reject was pressed: the block asks before anything is undone.
    Asking,
    /// The undo is under way.
    Busy,
    /// Why the last Reject didn't happen.
    Note(String),
}

/// Each change's mark, kept for the session's view while it is open.
#[derive(Default)]
pub struct Decisions(HashMap<ChangeKey, Mark>);

impl Decisions {
    pub fn get(&self, key: &ChangeKey) -> Option<&Mark> {
        self.0.get(key)
    }

    pub(super) fn set(&mut self, key: ChangeKey, mark: Mark) {
        self.0.insert(key, mark);
    }

    pub(super) fn forget(&mut self, key: &ChangeKey) {
        self.0.remove(key);
    }

    pub fn is_rejected(&self, key: &ChangeKey) -> bool {
        self.get(key) == Some(&Mark::Rejected)
    }
}

/// Every change of the conversation, oldest first.
pub fn changes(snapshot: &AgentSnapshot) -> impl Iterator<Item = (ChangeKey, &ToolDiff)> {
    snapshot.tool_calls.iter().flat_map(|call| {
        call.diffs
            .iter()
            .enumerate()
            .map(|(number, diff)| (ChangeKey::new(&call.id, number), diff))
    })
}

/// `diff` as the project crate undoes it.
pub fn edit_of(diff: &ToolDiff) -> Edit {
    Edit {
        old_text: diff.old_text.clone(),
        new_text: diff.new_text.clone(),
        shortened: diff.is_shortened(),
    }
}

impl AgentView {
    /// The mark on `key`, if the developer decided anything.
    pub fn change_mark(&self, key: &ChangeKey) -> Option<&Mark> {
        self.decisions.get(key)
    }

    /// What is said under the conversation's changes, oldest first: why a Reject didn't happen.
    pub fn change_notes(&self) -> Vec<String> {
        changes(&self.snapshot)
            .filter_map(|(key, _)| match self.decisions.get(&key) {
                Some(Mark::Note(note)) => Some(note.clone()),
                _ => None,
            })
            .collect()
    }

    /// The agent's edits to `reported` that weren't rejected one by one, oldest first.
    pub fn live_edits(&self, reported: &Path) -> Vec<Edit> {
        changes(&self.snapshot)
            .filter(|(key, diff)| {
                Path::new(&diff.path) == reported && !self.decisions.is_rejected(key)
            })
            .map(|(_, diff)| edit_of(diff))
            .collect()
    }

    /// Changes' Reject undid every edit left to `reported`: each of its changes is rejected.
    pub fn rejected_file(&mut self, reported: &Path, cx: &mut Context<Self>) {
        let keys: Vec<ChangeKey> = changes(&self.snapshot)
            .filter(|(_, diff)| Path::new(&diff.path) == reported)
            .map(|(key, _)| key)
            .collect();
        for key in keys {
            self.decisions.set(key, Mark::Rejected);
        }
        cx.notify();
    }

    /// Why Reject can't be offered for `key` now, if it can't.
    pub fn reject_refusal(&self, key: &ChangeKey) -> Option<&'static str> {
        let diff = self.change(key)?;
        if diff.is_shortened() {
            Some(SHORTENED)
        } else if diff.new_text.is_empty() {
            Some(ONLY_REMOVED)
        } else if self.busy_with(Path::new(&diff.path)) {
            Some(WORKING)
        } else {
            None
        }
    }

    /// The agent is working on `reported`, or is still working and one of its edits to it reads as
    /// creating the file: an adapter reports a rewrite of a file that way until the write is done,
    /// and undoing a creation removes the file.
    pub fn busy_with(&self, reported: &Path) -> bool {
        let working = matches!(
            self.snapshot.status,
            AgentStatus::Working | AgentStatus::WaitingPermission | AgentStatus::Cancelling
        );
        self.snapshot.working_on(reported)
            || working
                && self
                    .live_edits(reported)
                    .iter()
                    .any(|edit| edit.old_text.is_empty())
    }

    pub(super) fn change(&self, key: &ChangeKey) -> Option<&ToolDiff> {
        self.snapshot
            .tool_calls
            .iter()
            .find(|call| call.id == key.call)?
            .diffs
            .get(key.number)
    }
}
