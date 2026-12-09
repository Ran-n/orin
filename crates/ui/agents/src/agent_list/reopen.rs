/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:52:54.871863
+ Revised: 	2026/12/02 16:35:28.247895
*/

//! Reopening a closed session (Ctrl+Shift+T), as the Claude Code extension's Reopen Closed
//! Session does: the sessions closed in the open project since Orin started are remembered in
//! memory, the latest last, and the last one opens again in a new row with its name, its agent
//! loading or resuming it. A session whose agent offers neither isn't remembered.
//!
//! Doesn't own: how the agent opens it (`orin_agents` `engine/inbound.rs`) or the key
//! (`orin-ui-workspace` `layout/agent_keys.rs`).

use super::{AgentList, AgentTab, session_work::Start};
use crate::{shared::SharedAccess, shell_data::Workplace};
use gpui::{App, Context};
use orin_agents::Provider;
use std::collections::VecDeque;

/// The most closed sessions remembered; the oldest drops off past it.
pub const MAX_CLOSED: usize = 20;

/// A closed session, as needed to open it again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Closed {
    pub provider: Provider,
    /// How its agent opens it: a load or a resume of its id.
    pub again: orin_agents::Start,
    /// Its row's title when it closed.
    pub title: Option<String>,
}

/// The sessions closed in the open project, oldest first.
#[derive(Default)]
pub struct ClosedSessions(VecDeque<Closed>);

impl ClosedSessions {
    fn remember(&mut self, closed: Closed) {
        if self.0.len() == MAX_CLOSED {
            self.0.pop_front();
        }
        self.0.push_back(closed);
    }

    pub fn last(&self) -> Option<&Closed> {
        self.0.back()
    }

    pub fn oldest(&self) -> Option<&Closed> {
        self.0.front()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(super) fn forget(&mut self) {
        self.0.clear();
    }
}

impl AgentList {
    /// Remember a project's session as it closes, when its agent can open it again.
    pub(super) fn remember_closed(&mut self, tab: &AgentTab, cx: &App) {
        if !matches!(tab.place, Workplace::Project(_)) {
            return;
        }
        let snapshot = &tab.view.read(cx).snapshot;
        let Some(id) = snapshot.session_id.clone() else {
            return;
        };
        let Some(again) = orin_agents::Start::again(snapshot.reopen, id) else {
            return;
        };
        self.closed.remember(Closed {
            provider: tab.provider,
            again,
            title: snapshot.task_title(),
        });
    }

    /// Open the last closed session again; nothing when there is none, and the reason in the
    /// banner (such as the session limit) when it can't start now, keeping it to try again.
    pub fn reopen_last(&mut self, cx: &mut Context<Self>) {
        let (Some(closed), Some(folder)) = (self.closed.last().cloned(), self.folder.clone())
        else {
            return;
        };
        if let Some(reason) = self.launch_block(closed.provider, cx) {
            self.fail(reason, cx);
            return;
        }
        let start = Start {
            provider: closed.provider,
            place: Workplace::Project(folder),
            fixture: self.fixture_for(closed.provider),
            launch: self.launch_settings(closed.provider, cx),
            again: closed.again,
            title: closed.title,
        };
        if self.submit_start(start, cx) {
            self.closed.0.pop_back();
            tracing::info!(target: "orin::agents", provider = closed.provider.label(), "reopening a closed session");
        }
    }
}
