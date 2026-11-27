// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 10:40:00.000000
//+ Revised: 	2026/11/25 19:51:10.394683
// -----------------------------------------------------------------------------

//! Mission control's tab strip: the All agents tab, one tab per open agent, and + New agent.

use super::MISSION_NEW_AGENT_ID;
use crate::{
    agent_view::status_color,
    assets::Icon,
    controls::{ControlSpec, Emphasis, hint, measured},
    keymap,
    layout::{
        press_row,
        tab_look::{
            PLAIN_TAB_PADDING, TAB_PADDING, TabState, status_dot, strip_tab_box, tab_box, tab_name,
        },
        tab_strip::StripTab,
    },
    menus::{Menu, MenuPress},
    shared::SharedAccess,
    theme,
    workspace::Workspace,
};
use gpui::{
    AnyElement, App, Context, Div, EntityId, IntoElement, SharedString, Window, div, prelude::*,
    rgb,
};

const ALL_AGENTS_ID: &str = "mission-tab-all";

/// What the All agents tab says: every agent, as a live tile.
fn all_agents_tooltip(cx: &App) -> String {
    keymap::with_keys("Every agent as a live tile", "show_all_agents", cx)
}

impl Workspace {
    /// The tab strip above the regions.
    pub fn mission_tab_strip(&self, cx: &Context<Self>) -> Div {
        let colors = theme::colors();
        let tabs = self.open_tab_indices(cx).into_iter();
        let tabs = tabs.map(|index| self.mission_tab(index, cx)).collect();
        theme::row()
            .flex_shrink_0()
            .bg(rgb(colors.panel))
            .border_b_1()
            .border_color(rgb(colors.border))
            .child(self.all_agents_tab(cx))
            .child(self.tab_strips.mission.row("mission-tabs", tabs))
            .child(
                div()
                    .flex_shrink_0()
                    .pr_2()
                    .child(self.new_agent_button(cx)),
            )
    }

    /// The agent index of every open tab, in tab order.
    fn open_tab_indices(&self, cx: &Context<Self>) -> Vec<usize> {
        let list = self.agent_list.read(cx);
        self.mission
            .tabs
            .iter()
            .filter_map(|agent| {
                list.agents
                    .iter()
                    .position(|tab| tab.view.entity_id() == *agent)
            })
            .collect()
    }

    fn new_agent_button(&self, cx: &Context<Self>) -> impl IntoElement {
        ControlSpec::new(MISSION_NEW_AGENT_ID, &self.controls, cx)
            .enabled(!self.closing(cx))
            .emphasis(Emphasis::Ghost)
            .tooltip(keymap::with_keys("Start an agent", "new_agent", cx))
            .icon_text(Icon::Plus, "New agent", |view, window, cx| {
                view.toggle_menu(
                    MenuPress::new(Menu::NewAgent, MISSION_NEW_AGENT_ID),
                    window,
                    cx,
                )
            })
    }

    fn all_agents_tab(&self, cx: &Context<Self>) -> AnyElement {
        let open = TabState::from(!self.settings(cx).layout.mission.showing_agent);
        let count = self.agent_list.read(cx).agents.len();
        let tab = tab_box(ALL_AGENTS_ID, open)
            .flex_shrink_0()
            .pr_3()
            .tooltip(hint(all_agents_tooltip(cx)))
            .child(tab_name(format!("All agents ({count})"), open))
            .child(measured(ALL_AGENTS_ID, !self.closing(cx), &self.controls));
        press_row(tab, PLAIN_TAB_PADDING, cx, |view, _, cx| {
            view.show_all_agents(cx)
        })
        .into_any_element()
    }

    fn mission_tab(&self, index: usize, cx: &Context<Self>) -> StripTab {
        let list = self.agent_list.read(cx);
        let agent = list.agents[index].view.entity_id();
        let snapshot = &list.agents[index].view.read(cx).snapshot;
        let open = TabState::from(
            self.settings(cx).layout.mission.showing_agent
                && self.selected_agent(cx) == Some(agent),
        );
        let title = self.mission_tab_title(index, cx);
        let id = format!("mission-tab-{index}");
        let key = id.clone();
        let element = strip_tab_box(SharedString::from(id.clone()), open)
            .tooltip(hint(title.clone()))
            .child(status_dot(status_color(snapshot.status)))
            .child(tab_name(title, open))
            .child(self.close_mission_tab_button(index, agent, cx))
            .child(measured(id, !self.closing(cx), &self.controls));
        let element = press_row(element, TAB_PADDING, cx, move |view, window, cx| {
            view.select_mission_tab(index, window, cx)
        });
        StripTab {
            key,
            state: open,
            element: element.into_any_element(),
        }
    }

    /// The task the agent is working on, or its number when it has none yet.
    fn mission_tab_title(&self, index: usize, cx: &Context<Self>) -> String {
        let list = self.agent_list.read(cx);
        list.agents[index]
            .view
            .read(cx)
            .snapshot
            .task_title()
            .unwrap_or_else(|| format!("Agent {}", index + 1))
    }

    /// A press on a mission tab shows its agent and focuses it.
    fn select_mission_tab(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.open_agent_tab(index, cx);
        self.agent_list.read(cx).focus_selected(window, cx);
    }

    fn close_mission_tab_button(
        &self,
        index: usize,
        agent: EntityId,
        cx: &Context<Self>,
    ) -> AnyElement {
        ControlSpec::new(format!("close-mission-tab-{index}"), &self.controls, cx)
            .single_press()
            .enabled(!self.closing(cx))
            .tooltip("Close the tab (the agent keeps running)")
            .icon(Icon::Close, move |view, _, cx| {
                cx.stop_propagation();
                view.mission.tabs.retain(|open| *open != agent);
                if view.selected_agent(cx) == Some(agent) {
                    view.show_all_agents(cx);
                }
                cx.notify();
            })
    }
}
