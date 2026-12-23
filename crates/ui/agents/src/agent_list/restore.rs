/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 10:06:17.828002
+ Revised: 	2026/12/23 17:25:52.183755
*/

//! Bringing back the sessions that were open when Orin last closed the project: their ids, order,
//! selection and whether a step was cut off go in the project's history as it closes; when it
//! opens again each is reopened as a closed session is, one after another (adapters start one at
//! a time, so eight `npx` starts don't race), and the selection comes back. A session whose step
//! was cut off is asked to go on, or, with Settings › Agents' choice off, told why it stopped.
//!
//! Doesn't own: the history file (`history.rs`) or how a session opens again (`reopen.rs`).

use super::{AgentList, history::Turn, session_work::Start};
use crate::{shared::SharedAccess, shell_data::Workplace};
use gpui::{App, Context, EntityId};
use orin_agents::{
    AgentStatus,
    history::{History, OpenAtClose, OpenSession, SessionRecord},
};
use orin_settings::AfterRestart;
use std::collections::VecDeque;

/// Sent to a session whose step Orin's restart cut off, with Settings › Agents' choice on.
pub const CONTINUE: &str =
    "Continue where you left off; Orin was restarted in the middle of your last step.";
/// Shown in such a session with the choice off.
pub const INTERRUPTED: &str = "Orin restarted during this step. Send a message to go on";
const TARGET: &str = "orin::agents";

/// The sessions still to bring back, and what to do once they are.
#[derive(Default)]
pub struct Restore {
    queue: VecDeque<(OpenSession, SessionRecord)>,
    /// The project's session to select once all are back.
    selected: Option<usize>,
    /// Whether the session being brought back now had its step cut off; `None` while none is
    /// starting.
    starting: Option<bool>,
    /// The views of sessions whose step was cut off, waiting to be ready to be told so. Kept by
    /// view, not by session id: two sessions can report the same id (the test fixture does).
    pub(super) interrupted: Vec<EntityId>,
}

impl AgentList {
    /// How many sessions still wait to be brought back.
    #[cfg(all(test, feature = "test-support"))]
    pub(super) fn restore_queue_len(&self) -> usize {
        self.restore.queue.len()
    }

    /// What the history keeps as the project closes: each session's latest record, and the open
    /// ones (whose agent can open them again) in list order with the one selected.
    pub fn history_at_close(&mut self, cx: &App) -> Option<History> {
        self.note_sessions(Turn::Any, cx);
        let selected = self.selected_session(cx);
        let mut sessions = Vec::new();
        let mut shown = None;
        for (index, tab) in self.project_sessions().iter().enumerate() {
            let snapshot = &tab.view.read(cx).snapshot;
            let Some(id) = snapshot
                .session_id
                .clone()
                .filter(|_| snapshot.reopen.can())
            else {
                continue;
            };
            if selected == Some(index) {
                shown = Some(sessions.len());
            }
            sessions.push(OpenSession {
                provider: tab.provider,
                session_id: id,
                interrupted: snapshot.is_busy(),
            });
        }
        // Those not brought back yet are still open: they come back next time instead.
        if let Some(waiting) = self
            .restore
            .selected
            .filter(|_| !self.restore.queue.is_empty())
        {
            shown = Some(waiting);
        }
        sessions.extend(self.restore.queue.iter().map(|(open, _)| open.clone()));
        let mut history = self.history.loaded.as_ref()?.1.clone();
        history.set_open(OpenAtClose {
            sessions,
            selected: shown,
        });
        Some(history)
    }

    /// The project's history was read: bring back what was open when it closed.
    pub(super) fn restore_open(&mut self, history: &mut History, cx: &mut Context<Self>) {
        let (open, selected) = history.take_open();
        if open.is_empty() {
            return;
        }
        tracing::info!(target: TARGET, sessions = open.len(), "bringing back the sessions open when the project closed");
        self.restore = Restore {
            queue: open.into(),
            selected,
            starting: None,
            interrupted: Vec::new(),
        };
        self.restore_next(cx);
    }

    /// Start the next session to bring back; once none is left, select the one that was. It waits
    /// for a start under way, which asks again as it ends, and for its project to be shown.
    pub(super) fn restore_next(&mut self, cx: &mut Context<Self>) {
        if self.launching || self.is_in_background() || self.closing(cx) {
            return;
        }
        while let Some((open, record)) = self.restore.queue.pop_front() {
            if self.start_restored(&open, &record, cx) {
                return;
            }
        }
        if let Some(selected) = self.restore.selected.take()
            && selected < self.project_count()
        {
            self.select(selected, cx);
        }
    }

    /// Start one session again; `false` when it couldn't be asked, the reason in the banner.
    fn start_restored(
        &mut self,
        open: &OpenSession,
        record: &SessionRecord,
        cx: &mut Context<Self>,
    ) -> bool {
        let (Some(again), Some(folder)) = (record.start(), self.folder.clone()) else {
            return false;
        };
        if let Some(reason) = self.launch_block(record.provider, cx) {
            self.fail(reason, cx);
            return false;
        }
        let start = Start {
            provider: record.provider,
            place: Workplace::Project(folder),
            fixture: self.fixture_for(record.provider),
            launch: self.launch_settings(record.provider, cx),
            again,
            title: Some(record.title.clone()).filter(|title| !title.is_empty()),
        };
        let submitted = self.submit_start(start, cx);
        if submitted {
            self.restore.starting = Some(open.interrupted);
        }
        submitted
    }

    /// A session was added at `index`: when it is the one being brought back and its step was cut
    /// off, it is told so once ready.
    pub(super) fn note_restored(&mut self, index: usize) {
        let cut_off = self.restore.starting.take() == Some(true);
        if let Some(tab) = self.agents.get(index).filter(|_| cut_off) {
            self.restore.interrupted.push(tab.view.entity_id());
        }
    }

    /// The start under way ended, whatever came of it.
    pub(super) fn restored_start_over(&mut self) {
        self.restore.starting = None;
    }

    /// Tell each restored session whose step was cut off, once it is ready: ask it to go on, or
    /// say why it stopped, as Settings › Agents chooses.
    pub(super) fn continue_interrupted(&mut self, cx: &mut Context<Self>) {
        if self.restore.interrupted.is_empty() {
            return;
        }
        let go_on = self.settings(cx).agent_chat.after_restart == AfterRestart::Continue;
        let ready: Vec<usize> = self
            .project_sessions()
            .iter()
            .enumerate()
            .filter(|(_, tab)| {
                let view = tab.view.entity_id();
                self.restore.interrupted.contains(&view)
                    && tab.view.read(cx).snapshot.status == AgentStatus::Ready
            })
            .map(|(index, _)| index)
            .collect();
        for index in ready {
            let tab = &self.agents[index];
            let view = tab.view.entity_id();
            self.restore.interrupted.retain(|waiting| *waiting != view);
            if go_on {
                tab.view.update(cx, |view, cx| view.send_text(CONTINUE, cx));
            } else {
                tab.session
                    .lock()
                    .unwrap_or_else(|poison| poison.into_inner())
                    .note(INTERRUPTED);
            }
        }
    }
}
