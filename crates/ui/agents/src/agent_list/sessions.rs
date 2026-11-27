// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 12:23:28.340627
//+ Revised: 	2026/11/26 17:05:49.069278
// -----------------------------------------------------------------------------

//! Starting, following and stopping agent sessions.

use super::{
    AgentList, AgentListEvent, AgentStarted, AgentTab,
    preferences::Preferences,
    session_work::{
        Start, UNSENT_DRAFT, report_start, stop_on_own_thread, stop_session, stop_unlisted,
    },
};
use crate::{
    agent_view::{AgentAction, AgentView},
    events::Event,
    shared::SharedAccess,
    shell_data::ShellFolder,
};
use gpui::{Context, Entity, prelude::*};
use orin_agents::{AgentSession, Provider};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

pub const MAX_AGENT_SESSIONS: usize = 8;

pub fn provider_id(provider: Provider) -> &'static str {
    match provider {
        Provider::Claude => "claude",
        Provider::Codex => "codex",
        Provider::Gemini => "gemini",
    }
}

/// The session shown once the one at `closed` is gone and `left` remain: the same one, or the one
/// that takes the closed one's place.
fn selected_after_close(selected: usize, closed: usize, left: usize) -> usize {
    let moved = usize::from(closed < selected);
    (selected - moved).min(left.saturating_sub(1))
}

impl AgentList {
    pub fn launch(&mut self, provider: Provider, cx: &mut Context<Self>) {
        let Some(folder) = self.launchable_folder(provider, cx) else {
            return;
        };
        let sender = self.sender.clone();
        let start = Start {
            provider,
            folder,
            fixture: self.fixture_for(provider),
            tool_path: self.environment.path.clone(),
        };
        let submitted = self.submit(move || report_start(&start, &sender), cx);
        if submitted {
            self.launching = true;
            cx.notify();
        }
    }

    /// The open folder, when `provider` may start in it now.
    fn launchable_folder(&self, provider: Provider, cx: &Context<Self>) -> Option<ShellFolder> {
        self.folder
            .clone()
            .filter(|_| self.can_launch(provider, cx))
    }

    /// The test fixture that stands in for `provider`, when one is set up for Claude.
    fn fixture_for(&self, provider: Provider) -> Option<PathBuf> {
        self.test_agent
            .clone()
            .filter(|_| provider == Provider::Claude)
    }

    pub fn agent_ready(&mut self, started: AgentStarted, cx: &mut Context<Self>) {
        self.launching = false;
        let AgentStarted {
            generation,
            provider,
            result,
        } = started;
        let current = self.is_current_folder(generation, cx);
        match result {
            Ok(session) if current => self.add(provider, session, cx),
            // The project changed while the agent was starting: it has nothing to work on.
            Ok(session) => self.stop_stale(session, cx),
            Err(error) if current => self.start_failed(provider, &error, cx),
            Err(error) => tracing::warn!(%error, "Agent start failed in a folder since closed"),
        }
        cx.notify();
    }

    /// Whether the folder a start was made for is still the open one, and the list is not closing.
    fn is_current_folder(&self, generation: u64, cx: &Context<Self>) -> bool {
        self.folder
            .as_ref()
            .is_some_and(|folder| folder.generation == generation)
            && !self.closing(cx)
    }

    /// Stop a session that started for a folder no longer open, off the UI thread.
    fn stop_stale(&mut self, session: AgentSession, cx: &mut Context<Self>) {
        let session = Arc::new(Mutex::new(session));
        let kept = session.clone();
        if !self.try_submit(move || stop_unlisted(&session), cx) {
            // Dropped here, it would stop on the UI thread.
            stop_on_own_thread(kept);
        }
    }

    fn start_failed(&mut self, provider: Provider, error: &anyhow::Error, cx: &mut Context<Self>) {
        tracing::warn!(%error, "Agent start failed");
        self.fail(
            format!("{} could not start: {error:#}", provider.label()),
            cx,
        );
    }

    /// Give the started session a tab and show it.
    fn add(&mut self, provider: Provider, session: AgentSession, cx: &mut Context<Self>) {
        let tab = self.new_tab(provider, session, cx);
        self.agents.push(tab);
        let shown = self.agents.len() - 1;
        self.edit_settings(cx, |settings| {
            settings.active_session = shown;
            settings.selected_provider = provider_id(provider).into();
        });
        cx.emit(AgentListEvent::Shown);
        self.changed(cx);
    }

    /// The open project's folder, which the agents work in; empty without one.
    fn open_root(&self) -> PathBuf {
        self.folder
            .as_ref()
            .map(|folder| folder.root.clone())
            .unwrap_or_default()
    }

    /// A tab for the session: its conversation view, which the list follows.
    fn new_tab(
        &self,
        provider: Provider,
        session: AgentSession,
        cx: &mut Context<Self>,
    ) -> AgentTab {
        let session = Arc::new(Mutex::new(session));
        let (handle, controls) = (session.clone(), self.controls.clone());
        let view = cx.new(|cx| AgentView::new(handle, self.open_root(), controls, cx));
        Self::follow(&view, cx);
        AgentTab {
            provider,
            view,
            session,
            preferences: Preferences::default(),
            pending_options: Vec::new(),
        }
    }

    /// Redraw when the conversation changes, and pass on the files it asks to show.
    fn follow(view: &Entity<AgentView>, cx: &mut Context<Self>) {
        cx.observe(view, |_, _, cx| cx.notify()).detach();
        cx.subscribe(view, |_, _, action, cx| match action {
            AgentAction::OpenFile(path) => cx.emit(AgentListEvent::ReviewChange(path.clone())),
            AgentAction::OpenProjectFile(path) => cx.emit(AgentListEvent::OpenFile(path.clone())),
        })
        .detach();
    }

    /// Take the session at `index` off the list and stop it in the background. When the workers
    /// are too busy to take the stop (the banner says so) it stays listed, so it can be closed
    /// again, as is one with an unsent message. A stop that fails later is reported in the banner,
    /// and the session tries once more to end its processes when it is dropped.
    pub fn close(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(tab) = self.agents.get(index) else {
            return;
        };
        // Closing would drop the message with the session.
        if tab.view.read(cx).has_draft(cx) {
            self.fail(UNSENT_DRAFT, cx);
            return;
        }
        let session = tab.session.clone();
        let sender = self.sender.clone();
        let submitted = self.submit(
            move || {
                if sender.send(Event::Stopped(stop_session(&session))).is_err() {
                    tracing::debug!("Workspace closed during agent stop");
                }
            },
            cx,
        );
        if !submitted {
            return;
        }
        let selected = self.selected_session(cx).unwrap_or_default();
        let closed = self.agents.remove(index);
        cx.emit(AgentListEvent::Closed(closed.view.entity_id()));
        let shown = selected_after_close(selected, index, self.agents.len());
        self.edit_settings(cx, |settings| settings.active_session = shown);
        self.changed(cx);
    }

    /// Collect each session's news, then send or remember the choices that follow from it.
    pub fn poll(&mut self, cx: &mut Context<Self>) {
        for tab in &self.agents {
            tab.view.update(cx, |view, cx| view.poll(cx));
        }
        self.apply_preferences(cx);
        self.keep_pulsing(cx);
    }
}

#[cfg(test)]
mod tests;
