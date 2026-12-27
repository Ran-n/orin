/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 00:13:05.061861
+ Revised: 	2026/12/27 04:09:32.923023
*/

//! Mission control's All agents grid as the shell assembles it: one tile per running session,
//! in the order the agents list groups them (agents that need you first), in as many columns as
//! fit.

use super::header_title;
use crate::{
    agent_list::display_order,
    agent_tiles::{AgentTile, OpenTile, grid_columns},
    agent_view::AgentView,
    controls::reveals_focus,
    regions::RegionParts,
    texts::regions as texts,
    workspace::Workspace,
};
use gpui::{AnyElement, AppContext, Context, Div, Entity, ScrollHandle, div, prelude::*};

/// The tiles in a grid as many columns as `width` holds.
fn tile_grid(width: f32, tiles: impl IntoIterator<Item = Entity<AgentTile>>) -> Div {
    div()
        .grid()
        .grid_cols(grid_columns(width) as u16)
        .gap_2()
        .children(tiles)
}

/// The grid in the region's scrolling body, with its padding.
fn tiles_body(grid: Div, scroll: &ScrollHandle) -> AnyElement {
    let body = div()
        .id("agent-tiles")
        .size_full()
        .overflow_y_scroll()
        .p_2();
    reveals_focus(body, scroll).child(grid).into_any_element()
}

impl Workspace {
    /// One tile per session of the project, in the sessions' order; a closed session's tile goes
    /// with it. Chats have windows of their own.
    pub fn sync_tiles(&mut self, cx: &mut Context<Self>) {
        let agents: Vec<Entity<AgentView>> = self
            .agent_list
            .read(cx)
            .project_sessions()
            .iter()
            .map(|tab| tab.view.clone())
            .collect();
        let mut old = std::mem::take(&mut self.mission.tiles);
        let mut tiles = Vec::with_capacity(agents.len());
        for (index, agent) in agents.into_iter().enumerate() {
            let tile = match old.iter().position(|tile| tile.read(cx).agent == agent) {
                Some(at) => old.swap_remove(at),
                None => self.new_tile(agent, cx),
            };
            let unread = self.agent_list.read(cx).is_unread(index);
            tile.update(cx, |tile, cx| {
                tile.index = index;
                if tile.unread != unread {
                    tile.unread = unread;
                    cx.notify();
                }
            });
            tiles.push(tile);
        }
        self.mission.tiles = tiles;
    }

    fn new_tile(&self, agent: Entity<AgentView>, cx: &mut Context<Self>) -> Entity<AgentTile> {
        let controls = self.controls.clone();
        let tile = cx.new(|cx| AgentTile::new(agent, 0, controls, cx));
        cx.subscribe(&tile, |view, tile, _: &OpenTile, cx| {
            let index = tile.read(cx).index;
            view.open_agent_tab(index, cx);
        })
        .detach();
        tile
    }

    /// All agents: the tiles in as many columns as `width` holds, or the invitation to start
    /// one while none runs.
    pub fn tiles_parts(&self, width: f32, cx: &Context<Self>) -> RegionParts {
        if self.mission.tiles.is_empty() {
            return RegionParts {
                header: vec![header_title(texts::all_agents())],
                body: self.conversation.clone().into_any_element(),
                panel_ground: false,
            };
        }
        let statuses = self.agent_list.read(cx).statuses(cx);
        let tiles = display_order(&statuses)
            .into_iter()
            .filter_map(|index| self.mission.tiles.get(index).cloned());
        RegionParts {
            header: vec![header_title(texts::all_agents())],
            body: tiles_body(tile_grid(width, tiles), &self.mission.tiles_scroll),
            panel_ground: false,
        }
    }
}
