/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 01:24:47.445977
+ Revised: 	2026/12/02 16:35:24.657945
*/

//! What the developer has made of the files an agent changed: which they accepted, and what the
//! agent's edits to one file were, for undoing them.
//!
//! Paths are as the agent reported them, which is how `changed_files` holds them too. Doesn't own:
//! staging a file or undoing edits on disk (the project crate).

use super::{AgentSession, AgentSnapshot, AgentStatus, ToolDiff, limits::CUT_MARK, state::lock};
use std::path::{Path, PathBuf};

impl ToolDiff {
    /// Orin kept only the start of one of its texts, so the edit can't be reversed.
    pub fn is_shortened(&self) -> bool {
        self.old_text.ends_with(CUT_MARK) || self.new_text.ends_with(CUT_MARK)
    }
}

impl AgentSnapshot {
    /// The changed files the developer hasn't accepted yet.
    pub fn files_to_review(&self) -> usize {
        self.changed_files
            .iter()
            .filter(|path| !self.reviewed_files.contains(path))
            .count()
    }

    /// Every edit the agent reported to `path`, oldest first.
    pub fn edits_to(&self, path: &Path) -> Vec<ToolDiff> {
        self.tool_calls
            .iter()
            .flat_map(|call| &call.diffs)
            .filter(|diff| Path::new(&diff.path) == path)
            .cloned()
            .collect()
    }

    /// Whether the agent is still working and its newest tool call touches `path`.
    pub fn working_on(&self, path: &Path) -> bool {
        let working = matches!(
            self.status,
            AgentStatus::Working | AgentStatus::WaitingPermission | AgentStatus::Cancelling
        );
        working
            && self.tool_calls.last().is_some_and(|call| {
                call.locations
                    .iter()
                    .chain(&call.diff_paths)
                    .any(|touched| touched == path)
                    || call.diffs.iter().any(|diff| Path::new(&diff.path) == path)
            })
    }

    /// A file the agent changed again needs a fresh look.
    pub(super) fn changed_again(&mut self, paths: &[PathBuf]) {
        self.reviewed_files
            .retain(|reviewed| !paths.contains(reviewed));
    }
}

impl AgentSession {
    /// The developer accepted the agent's change to `path`; a file it didn't report is ignored.
    pub fn mark_reviewed(&self, path: &Path) {
        let mut state = lock(&self.state);
        let changed = state.changed_files.iter().any(|file| file == path);
        if changed && !state.reviewed_files.iter().any(|file| file == path) {
            state.reviewed_files.push(path.to_owned());
            tracing::debug!(target: "orin::agents", "a changed file was accepted");
        }
    }

    /// Orin's own note in the conversation, such as an undo the developer made.
    pub fn note(&self, text: &str) {
        lock(&self.state).notice(text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Provider, ToolCall};
    use std::sync::Arc;

    fn diff(path: &str, old_text: &str, new_text: &str) -> ToolDiff {
        ToolDiff {
            path: path.into(),
            old_text: old_text.into(),
            new_text: new_text.into(),
        }
    }

    fn call(diffs: Vec<ToolDiff>) -> Arc<ToolCall> {
        Arc::new(ToolCall {
            diff_paths: diffs.iter().map(|diff| PathBuf::from(&diff.path)).collect(),
            diffs,
            ..ToolCall::default()
        })
    }

    fn snapshot() -> AgentSnapshot {
        let mut state = AgentSnapshot::new(Provider::Claude);
        state.tool_calls = vec![
            call(vec![diff("a.rs", "1", "2"), diff("b.rs", "x", "y")]),
            call(vec![diff("a.rs", "2", "3")]),
        ];
        state.changed_files = vec![PathBuf::from("a.rs"), PathBuf::from("b.rs")];
        state.status = AgentStatus::Ready;
        state
    }

    #[test]
    fn unit_edits_to_a_file_come_oldest_first_and_only_its_own() {
        let edits = snapshot().edits_to(Path::new("a.rs"));
        assert_eq!(edits, vec![diff("a.rs", "1", "2"), diff("a.rs", "2", "3")]);
        assert!(snapshot().edits_to(Path::new("c.rs")).is_empty());
    }

    #[test]
    fn unit_accepted_files_stop_counting_until_changed_again() {
        let mut state = snapshot();
        assert_eq!(state.files_to_review(), 2);
        state.reviewed_files.push(PathBuf::from("a.rs"));
        assert_eq!(state.files_to_review(), 1);
        state.changed_again(&[PathBuf::from("a.rs")]);
        assert_eq!(state.files_to_review(), 2);
    }

    #[test]
    fn unit_working_on_is_the_newest_call_while_busy() {
        let mut state = snapshot();
        assert!(!state.working_on(Path::new("a.rs")), "not while ready");
        state.status = AgentStatus::Working;
        assert!(state.working_on(Path::new("a.rs")));
        assert!(
            !state.working_on(Path::new("b.rs")),
            "only the newest call counts"
        );
    }

    #[test]
    fn unit_a_cut_text_marks_the_diff_shortened() {
        assert!(!diff("a.rs", "x", "y").is_shortened());
        assert!(diff("a.rs", "x", &format!("y{CUT_MARK}")).is_shortened());
        assert!(diff("a.rs", &format!("x{CUT_MARK}"), "y").is_shortened());
    }
}
