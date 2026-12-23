/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 05:58:31.411471
+ Revised: 	2026/12/23 17:25:50.313572
*/

//! What the list tells of all its sessions at once: whether any works or asks for permission, and
//! handing them over to be stopped, the project's alone when the project closes.

use super::{AgentList, AgentTab};
use gpui::App;
use orin_agents::AgentSession;
use std::sync::{Arc, Mutex};

impl AgentList {
    /// Whether any agent's permission request is on screen, waiting for an answer.
    pub fn asking_permission(&self, cx: &App) -> bool {
        self.agents
            .iter()
            .any(|tab| !tab.view.read(cx).snapshot.pending_permissions.is_empty())
    }

    /// Whether any agent, in any open project or a chat, is in the middle of a turn.
    pub fn busy(&self, cx: &App) -> bool {
        self.every_tab().any(|tab| is_busy(tab, cx))
    }

    /// Whether any of the project's agents is in the middle of a turn, which leaving the project
    /// would cut off; chats go on.
    pub fn project_busy(&self, cx: &App) -> bool {
        self.project_sessions().iter().any(|tab| is_busy(tab, cx))
    }

    /// Hand the project's sessions over to be stopped with it, those a conversation is moving to
    /// included; chats belong to no project and stay.
    pub fn detach(&mut self) -> Vec<Arc<Mutex<AgentSession>>> {
        let project: Vec<AgentTab> = self.agents.drain(..self.project_count()).collect();
        sessions_of(&project)
    }

    /// Every session of every open project, chats' and those a conversation is moving to included.
    pub fn sessions(&self) -> Vec<Arc<Mutex<AgentSession>>> {
        sessions_of(self.every_tab())
    }
}

pub(super) fn is_busy(tab: &AgentTab, cx: &App) -> bool {
    tab.view.read(cx).snapshot.is_busy()
}

/// The sessions of `tabs`, those a conversation is moving to included.
pub(super) fn sessions_of<'a>(
    tabs: impl IntoIterator<Item = &'a AgentTab>,
) -> Vec<Arc<Mutex<AgentSession>>> {
    let sessions = tabs.into_iter().flat_map(|tab| {
        let moving = tab.switch.as_ref().map(orin_agents::EngineSwitch::session);
        std::iter::once(tab.session.clone()).chain(moving)
    });
    sessions.collect()
}
