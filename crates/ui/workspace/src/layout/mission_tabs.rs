/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 17:28:12.461584
+ Revised: 	2026/12/23 17:25:55.774946
*/

//! Mission control's tabs: All agents first, then one tab per agent opened from its tile, its
//! number key or + New agent, then + New agent at the right. Closing a tab leaves the agent
//! running; agent tabs last for the run, since sessions do.
//!
//! This module holds the state and how it follows the sessions; `strip` draws the tab strip.

mod strip;

use crate::{
    agent_tiles::AgentTile, regions::strategy, shared::SharedAccess, workspace::Workspace,
};
use gpui::{Context, Entity, EntityId, ScrollHandle};

/// + New agent in Mission control's tab strip.
pub const MISSION_NEW_AGENT_ID: &str = "mission-new-agent";

/// Mission control's state for this run: a tile per session, and the agents with a tab open.
#[derive(Default)]
pub struct MissionState {
    pub tiles: Vec<Entity<AgentTile>>,
    /// How far the grid is scrolled.
    pub tiles_scroll: ScrollHandle,
    /// Agents with a tab open, in the order they opened.
    pub tabs: Vec<EntityId>,
    /// The selection last seen, so only a new selection opens a tab.
    followed: Option<EntityId>,
}

impl Workspace {
    /// Select agent `index` and show it in its tab.
    pub fn open_agent_tab(&mut self, index: usize, cx: &mut Context<Self>) {
        self.agent_list
            .update(cx, |list, cx| list.select(index, cx));
        self.show_selected_tab(cx);
    }

    /// Show the selected agent's tab, opening it first.
    pub fn show_selected_tab(&mut self, cx: &mut Context<Self>) {
        let Some(agent) = self.selected_agent(cx) else {
            return;
        };
        if !self.mission.tabs.contains(&agent) {
            self.mission.tabs.push(agent);
        }
        self.mission.followed = Some(agent);
        self.edit_settings(cx, |settings| settings.layout.mission.showing_agent = true);
        self.changed(cx);
    }

    pub fn show_all_agents(&mut self, cx: &mut Context<Self>) {
        self.edit_settings(cx, |settings| settings.layout.mission.showing_agent = false);
        self.changed(cx);
    }

    /// Keep the tabs in step with the sessions: a closed session's tab goes, and a newly selected
    /// agent (just started, or picked by Ctrl+J) gets its tab where the layout opens agent tabs.
    pub fn follow_mission_tabs(&mut self, cx: &mut Context<Self>) {
        self.forget_closed_sessions(cx);
        let agent = self.selected_agent(cx);
        self.follow_selection(agent, cx);
        let lost = agent.is_none_or(|agent| !self.mission.tabs.contains(&agent));
        if lost && self.settings(cx).layout.mission.showing_agent {
            self.show_all_agents(cx);
        }
    }

    /// Take the selected agent as seen, so that All agents stays when a project's sessions come.
    pub(crate) fn stay_on_all_agents(&mut self, cx: &Context<Self>) {
        self.mission.followed = self.selected_agent(cx);
    }

    /// Drops the tabs of sessions that no longer exist in any open project.
    fn forget_closed_sessions(&mut self, cx: &Context<Self>) {
        let live: Vec<EntityId> = self
            .agent_list
            .read(cx)
            .every_tab()
            .map(|tab| tab.view.entity_id())
            .collect();
        self.mission.tabs.retain(|agent| live.contains(agent));
    }

    /// A newly selected agent gets its tab where the layout opens agent tabs.
    fn follow_selection(&mut self, agent: Option<EntityId>, cx: &mut Context<Self>) {
        if agent == self.mission.followed {
            return;
        }
        self.mission.followed = agent;
        let opens = strategy(self.settings(cx).layout.kind).opens_agent_tabs();
        if opens && agent.is_some() {
            self.show_selected_tab(cx);
        }
    }
}
