/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 12:23:28.340627
+ Revised: 	2026/12/23 17:25:52.498442
*/

//! Starting, following and stopping agent sessions, in the open project or in a chat's own folder.

use super::{
    AgentList, AgentListEvent, AgentStarted, AgentTab,
    session_work::{Start, report_start, stop_on_own_thread, stop_unlisted},
};
use crate::{shared::SharedAccess, shell_data::Workplace};
use gpui::Context;
use orin_agents::{AgentSession, Provider};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

pub const MAX_AGENT_SESSIONS: usize = 8;

pub fn provider_id(provider: Provider) -> &'static str {
    provider.id()
}

/// A session that has started, and the place it was started for.
pub(super) type Started = (Workplace, AgentSession);

impl AgentList {
    pub fn launch(&mut self, provider: Provider, cx: &mut Context<Self>) {
        let Some(folder) = self.folder.clone() else {
            return;
        };
        if self.can_launch(provider, cx) {
            self.start(provider, Workplace::Project(folder), cx);
        }
    }

    /// Start `provider` in `place` off the UI thread; `false` when it could not be asked.
    pub(super) fn start(
        &mut self,
        provider: Provider,
        place: Workplace,
        cx: &mut Context<Self>,
    ) -> bool {
        let start = Start {
            provider,
            place,
            fixture: self.fixture_for(provider),
            launch: self.launch_settings(provider, cx),
            again: orin_agents::Start::New,
            title: None,
        };
        self.submit_start(start, cx)
    }

    /// Hand `start` to a worker; `false` when none could take it.
    pub(super) fn submit_start(&mut self, start: Start, cx: &mut Context<Self>) -> bool {
        let sender = self.sender.clone();
        let submitted = self.submit(move || report_start(&start, &sender), cx);
        if submitted {
            self.launching = true;
            cx.notify();
        }
        submitted
    }

    /// The test fixture that stands in for `provider`, when one is set up for it.
    pub(super) fn fixture_for(&self, provider: Provider) -> Option<PathBuf> {
        self.test_agent.clone().filter(|_| self.stands_in(provider))
    }

    /// A start ended: its session joins the project it was started for, shown or set aside, and
    /// the next one waiting to be brought back starts.
    pub fn agent_ready(&mut self, started: AgentStarted, cx: &mut Context<Self>) {
        self.launching = false;
        match self.aside_of(&started.place) {
            Some(place) => self.in_background(place, cx, |list, cx| list.take_start(started, cx)),
            None => self.take_start(started, cx),
        }
        self.restore_next(cx);
        cx.notify();
    }

    fn take_start(&mut self, started: AgentStarted, cx: &mut Context<Self>) {
        let AgentStarted {
            place,
            provider,
            result,
        } = started;
        let current = self.is_current_place(&place, cx);
        match result {
            Ok(session) if current => self.add(provider, (place, session), cx),
            // The project changed while the agent was starting: it has nothing to work on.
            Ok(session) => self.stop_stale((place, session), cx),
            Err(error) if current => self.start_failed(provider, &error, cx),
            Err(error) => {
                tracing::warn!(%error, "Agent start failed in a folder since closed");
                let reason = format!("{} could not start: {error:#}", provider.label());
                // The project closed, so the banner has nothing to add.
                let _unsaid = self.forget_replacement(reason, cx);
            }
        }
        if current {
            self.restored_start_over();
        }
    }

    /// Whether the place a start was made for is still wanted, and the list is not closing: a
    /// chat's always is, a project's while its folder is the open one.
    fn is_current_place(&self, place: &Workplace, cx: &Context<Self>) -> bool {
        let wanted = match place {
            Workplace::Chat(_) => true,
            Workplace::Project(started) => self
                .folder
                .as_ref()
                .is_some_and(|folder| folder.generation == started.generation),
        };
        wanted && !self.closing(cx)
    }

    /// Stop a session that started for a place no longer wanted, off the UI thread; a chat's
    /// folder goes with it.
    pub(super) fn stop_stale(&mut self, (place, session): Started, cx: &mut Context<Self>) {
        let session = Arc::new(Mutex::new(session));
        let chat = place.chat().map(PathBuf::from);
        let (kept, kept_chat) = (session.clone(), chat.clone());
        if !self.try_submit(move || stop_unlisted(&session, chat.as_deref()), cx) {
            // Dropped here, it would stop on the UI thread.
            stop_on_own_thread(kept, kept_chat);
        }
    }

    fn start_failed(&mut self, provider: Provider, error: &anyhow::Error, cx: &mut Context<Self>) {
        tracing::warn!(%error, "Agent start failed");
        let reason = format!("{} could not start: {error:#}", provider.label());
        if let Some(reason) = self.forget_replacement(reason, cx) {
            self.fail(reason, cx);
        }
    }

    /// Give the started session a tab and show it: a project's in the project's column, a new
    /// chat's in a window of its own.
    fn add(&mut self, provider: Provider, (place, session): Started, cx: &mut Context<Self>) {
        let Some(session) = self.carry_into((provider, &place), session, cx) else {
            return;
        };
        let mut tab = self.new_tab(provider, (place, session), cx);
        let replaced = self.replaced_slot(provider, &mut tab, cx);
        let chat = tab.chat().map(PathBuf::from);
        let shown = replaced.unwrap_or_else(|| self.slot_for(&tab));
        self.agents.insert(shown, tab);
        self.edit_settings(cx, |settings| {
            settings.selected_provider = provider_id(provider).into();
        });
        match chat {
            Some(folder) if replaced.is_none() => cx.emit(AgentListEvent::ChatStarted(folder)),
            Some(_) => {}
            None => {
                self.show_project_session(shown, cx);
                self.note_restored(shown);
                self.give_held_message(provider, shown, cx);
            }
        }
        self.changed(cx);
    }

    /// Where a new tab goes: a project's after the project's others, before the chats; a chat's
    /// at the end.
    fn slot_for(&self, tab: &AgentTab) -> usize {
        match tab.place {
            Workplace::Project(_) => self.project_count(),
            Workplace::Chat(_) => self.agents.len(),
        }
    }

    /// Select the project's session at `index` and have its column shown, if its project is.
    fn show_project_session(&mut self, index: usize, cx: &mut Context<Self>) {
        self.set_active(index, cx);
        if !self.is_in_background() {
            cx.emit(AgentListEvent::Shown);
        }
    }

    /// Collect the news of every open project's sessions and the chats', and do what follows.
    pub fn poll(&mut self, cx: &mut Context<Self>) {
        self.poll_sessions(cx);
        self.for_each_aside(cx, Self::poll_sessions);
        self.follow_rows(cx);
        self.keep_pulsing(cx);
    }

    /// Collect each session's news, then send or remember the choices that follow from it.
    fn poll_sessions(&mut self, cx: &mut Context<Self>) {
        for tab in &self.agents {
            tab.view.update(cx, |view, cx| view.poll(cx));
        }
        self.follow_unread(cx);
        self.step_switches(cx);
        self.apply_preferences(cx);
        self.note_session_models(cx);
        self.record_sessions(cx);
        self.forget_unreopenable(cx);
        self.continue_interrupted(cx);
    }
}

#[cfg(test)]
mod tests;
