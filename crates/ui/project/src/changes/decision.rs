/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 01:24:47.489770
+ Revised: 	2026/12/02 16:35:29.706041
*/

//! Accept and Reject for the chosen file in Changes.
//!
//! Accept stages the file in Git (outside Git it only marks it reviewed) and the row then reads
//! "Accepted". Reject asks in place first; then the window hands over the agent's edits to the
//! file, which are undone off the UI thread, or says why it can't (an unsaved tab of the file).
//! Every refusal and failure is said in the bar.
//!
//! Doesn't own: undoing or staging on disk (`orin_project`), where the edits come from or what
//! the conversation is told (the window, through [`ChangesEvent`]).

mod bar;

use super::{AgentFile, ChangedFile, ChangesEvent, ChangesView, Tracking, render::slashed};
use crate::{
    events::{Decided, Event},
    project_errors::project_error_message,
    shared::SharedAccess,
};
use gpui::Context;
use orin_project::{Edit, Project, RevertError};
use std::path::Path;

pub(super) const WORKING: &str = "The agent is still working on this file";
pub(super) const NOT_STARTED: &str = "Orin is busy. Try again in a moment.";

/// Where the chosen file's decision stands.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in crate::changes) enum Decision {
    #[default]
    Idle,
    /// Reject was pressed: the bar asks before anything is undone.
    Asking,
    /// Staging or undoing is under way.
    Busy,
    /// Why the last decision couldn't be carried out.
    Note(String),
}

impl ChangesView {
    /// Whether the selected agent's change to `file` was accepted.
    pub(in crate::changes) fn accepted(&self, file: &ChangedFile) -> bool {
        self.agent
            .as_ref()
            .is_some_and(|agent| agent.reviewed.contains(&file.reported))
    }

    /// `Ok` while a decision can be made on `file`; otherwise why not, for the tooltip.
    pub(in crate::changes) fn decidable(
        &self,
        file: &ChangedFile,
        cx: &Context<Self>,
    ) -> Result<(), &'static str> {
        let working = self
            .agent
            .as_ref()
            .is_some_and(|agent| agent.working.contains(&file.reported));
        if working {
            return Err(WORKING);
        }
        if self.decision == Decision::Busy || self.closing(cx) {
            return Err(NOT_STARTED);
        }
        Ok(())
    }

    /// Stage the file in Git; outside Git, only mark it reviewed.
    pub(in crate::changes) fn accept(&mut self, file: ChangedFile, cx: &mut Context<Self>) {
        let Some(session) = self.listing.as_ref().map(|listing| listing.session) else {
            return;
        };
        let pending = AgentFile { session, file };
        match self.tracking() {
            Tracking::Git => {
                let path = pending.file.path.clone();
                self.start(
                    pending,
                    move |project| Decided::Staged(project.git_stage(&path)),
                    cx,
                )
            }
            Tracking::Untracked => self.finish(pending, Decided::Staged(Ok(())), cx),
        }
    }

    /// Ask the window for the agent's edits to the file; it answers with [`Self::undo`] or
    /// [`Self::refuse`].
    pub(in crate::changes) fn ask_undo(&mut self, file: ChangedFile, cx: &mut Context<Self>) {
        let Some(session) = self.listing.as_ref().map(|listing| listing.session) else {
            return;
        };
        self.decision = Decision::Busy;
        cx.emit(ChangesEvent::Undo(AgentFile { session, file }));
        cx.notify();
    }

    /// Undo `edits` (oldest first) to the target's file: the agent's edits the window found.
    pub fn undo(&mut self, target: AgentFile, edits: Vec<Edit>, cx: &mut Context<Self>) {
        let path = target.file.path.clone();
        let work = move |project: &Project| Decided::Undone(project.revert_edits(&path, &edits));
        self.start(target, work, cx);
    }

    /// One of an agent's changes was undone from its conversation: count and read again now, as
    /// after Reject here, rather than wait for the disk watcher.
    pub fn change_undone(&mut self, cx: &mut Context<Self>) {
        self.reread(cx);
    }

    /// The decision couldn't be carried out, for the reason given.
    pub fn refuse(&mut self, note: String, cx: &mut Context<Self>) {
        self.decision = Decision::Note(note);
        self.pending = None;
        cx.notify();
    }

    /// Run `work` on a worker; its answer comes back as [`Event::ChangeDecided`].
    fn start(
        &mut self,
        pending: AgentFile,
        work: impl FnOnce(&Project) -> Decided + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        let Some(project) = self.project.read(cx).project.clone() else {
            return self.refuse(NOT_STARTED.to_owned(), cx);
        };
        let generation = self.decision_generation + 1;
        let sender = self.sender.clone();
        let started = self.try_submit(
            move || {
                let outcome = work(&project);
                if sender.send(Event::ChangeDecided { generation, outcome }).is_err() {
                    tracing::debug!(target: "orin::desktop", "the window closed while a change was decided");
                }
            },
            cx,
        );
        if started {
            self.decision_generation = generation;
            self.decision = Decision::Busy;
            self.pending = Some(pending);
        } else {
            self.refuse(NOT_STARTED.to_owned(), cx);
        }
        cx.notify();
    }

    /// The worker's answer for the decision under way.
    pub fn decided(&mut self, outcome: Decided, cx: &mut Context<Self>) {
        match self.pending.take() {
            Some(pending) => self.finish(pending, outcome, cx),
            None => {
                tracing::debug!(target: "orin::desktop", "a decision answered after it was dropped")
            }
        }
    }

    fn finish(&mut self, pending: AgentFile, outcome: Decided, cx: &mut Context<Self>) {
        let AgentFile { session, file } = pending;
        let result = match outcome {
            Decided::Staged(result) => result
                .inspect_err(|error| log_failure(error))
                .map(|()| ChangesEvent::Accepted {
                    session,
                    reported: file.reported.clone(),
                })
                .map_err(|error| project_error_message(&error).to_owned()),
            Decided::Undone(result) => result
                .inspect_err(|error| log_failure(error))
                .map(|_| ChangesEvent::Undone {
                    session,
                    path: file.path.clone(),
                    reported: file.reported.clone(),
                })
                .map_err(|error| undo_failure(&file.path, &error)),
        };
        match result {
            Ok(event) => {
                self.decision = Decision::Idle;
                cx.emit(event);
                self.reread(cx);
            }
            Err(note) => {
                self.decision = Decision::Note(note);
            }
        }
        cx.notify();
    }

    /// Whether `file`'s change was accepted, for the test driver.
    pub fn is_accepted(&self, file: &ChangedFile) -> bool {
        self.accepted(file)
    }

    /// What the bar says beside the buttons, for the test driver: the question, or the note on a
    /// failed decision.
    pub fn decision_note(&self) -> Option<String> {
        match &self.decision {
            Decision::Asking => self.chosen_file().map(|file| bar::ask_text(&file.path)),
            Decision::Note(note) => Some(note.clone()),
            Decision::Idle | Decision::Busy => None,
        }
    }

    /// Another file, or another agent, starts with nothing asked or said.
    pub(super) fn forget_decision(&mut self) {
        if self.decision != Decision::Busy {
            self.decision = Decision::Idle;
        }
    }
}

/// What the bar says when an undo didn't happen.
fn undo_failure(path: &Path, error: &RevertError) -> String {
    match error {
        RevertError::Project(error) => project_error_message(error).to_owned(),
        RevertError::Tracked => tracked_text(path),
        _ => refused_text(path),
    }
}

fn log_failure(error: &dyn std::error::Error) {
    tracing::warn!(target: "orin::project", %error, "a decision on a changed file failed");
}

/// The note when the agent's edits can't be found as it made them.
pub fn refused_text(path: &Path) -> String {
    format!(
        "Can't undo: {} changed after the agent's edit. Edit it by hand from Open file",
        slashed(path)
    )
}

/// The note when undoing would remove a file Git tracks as one the agent created.
pub fn tracked_text(path: &Path) -> String {
    format!(
        "Can't undo: Git tracks {}, so Orin won't remove it. Edit it by hand from Open file",
        slashed(path)
    )
}

/// The note when the file has unsaved edits in a tab.
pub fn unsaved_text(path: &Path) -> String {
    format!("Save or reload {} first", slashed(path))
}
