/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 01:20:05.329058
+ Revised: 	2026/12/27 04:03:58.446350
*/

//! Closing a session: it leaves the list and stops on a worker, unless it holds an unsent message.
//! A chat's folder is deleted once its engine has ended, and its window goes.

use super::{AgentList, AgentListEvent, AgentTab, session_work::end_session};
use crate::{events::Event, shared::SharedAccess};
use gpui::Context;
use orin_agents::AgentSession;
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

/// The session shown once the one at `closed` is gone and `left` remain: the same one, or the one
/// that takes the closed one's place.
pub(super) fn selected_after_close(selected: usize, closed: usize, left: usize) -> usize {
    let moved = usize::from(closed < selected);
    (selected - moved).min(left.saturating_sub(1))
}

/// What a closed session leaves to end off the UI thread: its engines, the one a conversation was
/// moving to included, and a chat's folder.
struct Ending {
    sessions: Vec<Arc<Mutex<AgentSession>>>,
    chat: Option<PathBuf>,
}

impl Ending {
    fn of(tab: &AgentTab) -> Self {
        let moving = tab.switch.as_ref().map(orin_agents::EngineSwitch::session);
        Self {
            sessions: std::iter::once(tab.session.clone()).chain(moving).collect(),
            chat: tab.chat().map(PathBuf::from),
        }
    }
}

impl AgentList {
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
            self.fail(crate::texts::sessions::unsent_draft(), cx);
            return;
        }
        if !self.end_in_background(Ending::of(tab), cx) {
            return;
        }
        let selected = self.selected_session(cx).unwrap_or_default();
        let closed = self.agents.remove(index);
        self.remember_closed(&closed, cx);
        cx.emit(AgentListEvent::Closed(closed.view.entity_id()));
        match closed.chat() {
            Some(folder) => cx.emit(AgentListEvent::ChatEnded(folder.to_owned())),
            None => {
                let shown = selected_after_close(selected, index, self.project_count());
                self.set_active(shown, cx);
            }
        }
        self.changed(cx);
    }

    /// End what `ending` holds on a worker, reporting how it went; `false` when no worker took it
    /// (the banner says so).
    fn end_in_background(&self, ending: Ending, cx: &mut Context<Self>) -> bool {
        let sender = self.sender.clone();
        self.submit(
            move || {
                let ended = end_session(&ending.sessions, ending.chat.as_deref())
                    .map_err(|left| left.sentence().to_owned());
                if sender.send(Event::Stopped(ended)).is_err() {
                    tracing::debug!("Workspace closed during agent stop");
                }
            },
            cx,
        )
    }

    /// Stop `session` on a worker, reporting how it went; `false` when no worker took it (the
    /// banner says so).
    pub(super) fn stop_in_background(
        &self,
        session: Arc<Mutex<AgentSession>>,
        cx: &mut Context<Self>,
    ) -> bool {
        let ending = Ending {
            sessions: vec![session],
            chat: None,
        };
        self.end_in_background(ending, cx)
    }
}
