/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 09:37:52.050846
+ Revised: 	2026/12/02 16:35:28.072955
*/

//! What the history menu does with a past session: reopen it as a closed one is reopened, or
//! select it when it is open already; forget it on its row's ×, and once its agent no longer has
//! it.
//!
//! Doesn't own: keeping the record (`history.rs`) or the menu (`orin-ui-workspace`
//! `menus/history_menu.rs`).

use super::{AgentList, AgentListEvent, session_work::Start};
use crate::{shared::SharedAccess, shell_data::Workplace};
use gpui::Context;
use orin_agents::{AgentStatus, Provider, history::SessionRecord};

impl AgentList {
    /// Forget a past session, as its row's × asks, or once the agent no longer has it.
    pub fn forget_past_session(&mut self, provider: Provider, id: &str, cx: &mut Context<Self>) {
        let Some((_, history)) = &mut self.history.loaded else {
            return;
        };
        if history.remove(provider, id) {
            let copy = history.clone();
            self.write_history(&copy, cx);
            cx.notify();
        }
    }

    /// Open a past session again: select it when it is open, else start it as a closed one is.
    pub fn reopen_past(&mut self, record: &SessionRecord, cx: &mut Context<Self>) {
        let open = self.project_sessions().iter().position(|tab| {
            tab.provider == record.provider
                && tab.view.read(cx).snapshot.session_id.as_deref() == Some(&record.session_id)
        });
        if let Some(index) = open {
            self.select(index, cx);
            cx.emit(AgentListEvent::Shown);
            return;
        }
        let (Some(again), Some(folder)) = (record.start(), self.folder.clone()) else {
            return;
        };
        if let Some(reason) = self.launch_block(record.provider, cx) {
            self.fail(reason, cx);
            return;
        }
        let start = Start {
            provider: record.provider,
            place: Workplace::Project(folder),
            fixture: self.fixture_for(record.provider),
            launch: self.launch_settings(record.provider, cx),
            again,
            title: Some(record.title.clone()).filter(|title| !title.is_empty()),
        };
        self.submit_start(start, cx);
    }

    /// A session the agent no longer has leaves the history once it fails to reopen.
    pub(super) fn forget_unreopenable(&mut self, cx: &mut Context<Self>) {
        let gone: Vec<(Provider, String)> = self
            .project_sessions()
            .iter()
            .filter_map(|tab| {
                let snapshot = &tab.view.read(cx).snapshot;
                let failed = snapshot.status == AgentStatus::Failed
                    && snapshot
                        .error
                        .as_deref()
                        .is_some_and(|error| error.starts_with(orin_agents::REOPEN_FAILED));
                failed
                    .then(|| snapshot.session_id.clone())
                    .flatten()
                    .map(|id| (tab.provider, id))
            })
            .collect();
        for (provider, id) in gone {
            self.forget_past_session(provider, &id, cx);
        }
    }
}
