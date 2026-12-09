/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 05:58:31.411471
+ Revised: 	2026/12/02 16:35:27.353403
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

    /// Whether any agent, a chat's included, is in the middle of a turn.
    pub fn busy(&self, cx: &App) -> bool {
        self.agents.iter().any(|tab| is_busy(tab, cx))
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

    /// Every session, chats' and those a conversation is moving to included.
    pub fn sessions(&self) -> Vec<Arc<Mutex<AgentSession>>> {
        sessions_of(&self.agents)
    }
}

fn is_busy(tab: &AgentTab, cx: &App) -> bool {
    tab.view.read(cx).snapshot.is_busy()
}

/// The sessions of `tabs`, those a conversation is moving to included.
fn sessions_of(tabs: &[AgentTab]) -> Vec<Arc<Mutex<AgentSession>>> {
    let moving = tabs.iter().filter_map(|tab| tab.switch.as_ref());
    let moving = moving.map(orin_agents::EngineSwitch::session);
    let shown = tabs.iter().map(|tab| tab.session.clone());
    shown.chain(moving).collect()
}
