/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 04:27:13.783505
+ Revised: 	2026/12/27 04:04:03.004838
*/

//! Accept and Reject on one change in the conversation: one edit call's diff.
//!
//! Accept only marks the change. Reject asks in place, then the workspace checks that no unsaved
//! tab holds the file and hands the undo back ([`AgentView::undo_change`]), which reverses that
//! one edit off the UI thread. A rejected change no longer counts among the agent's edits to its
//! file ([`AgentView::live_edits`]), so Changes' Reject undoes only what is left.
//!
//! Doesn't own: the buttons (`agent_layout/diff_decision.rs`), undoing on disk
//! (`orin_project::Project::revert_edit`) or the unsaved-tab check (the workspace).

mod later;
mod marks;
#[cfg(test)]
mod tests;

use super::{AgentAction, AgentView};
use crate::texts::changes as texts;
use gpui::Context;
use orin_project::{Edit, Project, RevertError, UndoneEdit};
use orin_ui_shared::project_errors::project_error_message;
use std::path::{Path, PathBuf};

pub use marks::{ChangeKey, Decisions, Mark, changes, edit_of};

/// The workspace's part of a Reject: the change, and its file as the agent reported it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangeUndo {
    pub key: ChangeKey,
    pub reported: PathBuf,
}

impl AgentView {
    pub fn accept_change(&mut self, key: ChangeKey, cx: &mut Context<Self>) {
        self.decisions.set(key, Mark::Accepted);
        cx.notify();
    }

    pub fn ask_reject(&mut self, key: ChangeKey, cx: &mut Context<Self>) {
        self.decisions.set(key, Mark::Asking);
        cx.notify();
    }

    pub fn cancel_reject(&mut self, key: &ChangeKey, cx: &mut Context<Self>) {
        self.decisions.forget(key);
        cx.notify();
    }

    /// Undo was pressed: refuse when a later change touched the same text, else ask the workspace.
    pub fn confirm_reject(&mut self, key: ChangeKey, cx: &mut Context<Self>) {
        let Some(diff) = self.change(&key) else {
            return self.cancel_reject(&key, cx);
        };
        let reported = PathBuf::from(&diff.path);
        if later::touched_later(&self.snapshot, &key, &self.decisions) {
            self.decisions
                .set(key, Mark::Note(texts::later_change().to_owned()));
        } else {
            self.decisions.set(key.clone(), Mark::Busy);
            cx.emit(AgentAction::UndoChange(ChangeUndo { key, reported }));
        }
        cx.notify();
    }

    /// The workspace refused the undo, for the reason given.
    pub fn refuse_change(&mut self, key: ChangeKey, note: String, cx: &mut Context<Self>) {
        self.decisions.set(key, Mark::Note(note));
        cx.notify();
    }

    /// Reverse the change on disk, off the UI thread.
    pub fn undo_change(&mut self, key: ChangeKey, cx: &mut Context<Self>) {
        let Some(diff) = self.change(&key) else {
            return self.cancel_reject(&key, cx);
        };
        let root = self.root.clone();
        let reported = PathBuf::from(&diff.path);
        let edit = edit_of(diff);
        self.decisions.set(key.clone(), Mark::Busy);
        let work = cx
            .background_executor()
            .spawn(async move { undo_on_disk(&root, &reported, &edit) });
        cx.spawn(async move |view, cx| {
            let undone = work.await;
            let shown = view.update(cx, |view, cx| view.change_undone(key, undone, cx));
            if shown.is_err() {
                tracing::debug!(target: "orin::agents", "conversation closed while a change was undone");
            }
        })
        .detach();
        cx.notify();
    }

    fn change_undone(
        &mut self,
        key: ChangeKey,
        undone: Result<(PathBuf, UndoneEdit), RevertError>,
        cx: &mut Context<Self>,
    ) {
        match undone {
            Ok((path, undone)) => {
                self.decisions.set(key, Mark::Rejected);
                let shown = path.to_string_lossy().replace('\\', "/");
                self.note_change_undone(&shown, &undone, cx);
                cx.emit(AgentAction::Reverted(path));
            }
            Err(error) => {
                tracing::warn!(target: "orin::agents", %error, "a change could not be undone");
                self.decisions.set(key, Mark::Note(failure_text(&error)));
            }
        }
        cx.notify();
    }
}

/// Open the project at `root` and undo `edit` to the file the agent reported as `reported`.
fn undo_on_disk(
    root: &Path,
    reported: &Path,
    edit: &Edit,
) -> Result<(PathBuf, UndoneEdit), RevertError> {
    let project = Project::open(root)?;
    let path = project.reported_change(reported)?;
    let undone = project.revert_edit(&path, edit)?;
    Ok((path, undone))
}

/// What the block says when the undo didn't happen.
pub fn failure_text(error: &RevertError) -> String {
    match error {
        RevertError::Project(error) => project_error_message(error).to_owned(),
        refusal => texts::not_undone(lowercase_first(&refusal.sentence())),
    }
}

fn lowercase_first(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_lowercase().chain(chars).collect()
    })
}
