/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 10:40:00.000000
+ Revised: 	2026/12/27 04:09:32.230174
*/

//! Mission control's tab strip: the All agents tab, one tab per open agent, and + New agent.

use super::MISSION_NEW_AGENT_ID;
use crate::{
    agent_list::{rename::rename_element, unread::unread_dot},
    agent_view::status_color,
    assets::Icon,
    controls::{ControlSpec, Emphasis, hint, measured},
    keymap,
    layout::{
        agent_tab_menu, press_row,
        tab_look::{
            PLAIN_TAB_PADDING, TAB_PADDING, TabState, status_dot, strip_tab_box, tab_box, tab_name,
        },
        tab_strip::StripTab,
    },
    menus::{Menu, MenuPress},
    shared::SharedAccess,
    shell_data::RenameSpot,
    texts::tabs as texts,
    theme,
    workspace::Workspace,
};
use gpui::{
    AnyElement, App, Context, Div, EntityId, IntoElement, MouseButton, SharedString, Window,
    prelude::*, rgb,
};

const ALL_AGENTS_ID: &str = "mission-tab-all";

/// What the All agents tab says: every agent, as a live tile.
fn all_agents_tooltip(cx: &App) -> String {
    keymap::with_keys(texts::all_agents_hint(), "show_all_agents", cx)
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
                crate::theme::row()
                    .flex_shrink_0()
                    .gap_1()
                    .pr_2()
                    .child(self.new_agent_button(cx))
                    .child(self.history_button(crate::layout::MISSION_HISTORY_ID, cx)),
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
            .tooltip(keymap::with_keys(texts::start_an_agent(), "new_agent", cx))
            .icon_text(Icon::Plus, texts::new_agent(), |view, window, cx| {
                view.toggle_menu(
                    MenuPress::new(Menu::NewAgent, MISSION_NEW_AGENT_ID),
                    window,
                    cx,
                )
            })
    }

    fn all_agents_tab(&self, cx: &Context<Self>) -> AnyElement {
        let open = TabState::from(!self.settings(cx).layout.mission.showing_agent);
        let count = self.agent_list.read(cx).project_count();
        let tab = tab_box(ALL_AGENTS_ID, open)
            .flex_shrink_0()
            .pr_3()
            .tooltip(hint(all_agents_tooltip(cx)))
            .child(tab_name(texts::all_agents(count), open))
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
        let field = list.rename_field(index, RenameSpot::Tab);
        let renaming = field.is_some();
        let name = match field {
            Some(field) => rename_element(&self.agent_list, field),
            None => tab_name(title.clone(), open).into_any_element(),
        };
        let element = strip_tab_box(SharedString::from(id.clone()), open)
            .tooltip(hint(title))
            .child(status_dot(status_color(snapshot.status)))
            .children(list.is_unread(index).then(unread_dot))
            .child(name)
            .child(self.close_mission_tab_button(index, agent, cx))
            .child(measured(id.clone(), !self.closing(cx), &self.controls));
        let element = if renaming {
            element
        } else {
            let menu = agent_tab_menu(index, id, cx);
            press_row(element, TAB_PADDING, cx, move |view, window, cx| {
                view.select_mission_tab(index, window, cx)
            })
            .on_mouse_down(MouseButton::Right, menu)
        };
        StripTab {
            key,
            state: open,
            element: element.into_any_element(),
        }
    }

    /// The task the agent is working on, or its name ("Orin 2") when it has none yet.
    fn mission_tab_title(&self, index: usize, cx: &Context<Self>) -> String {
        let list = self.agent_list.read(cx);
        list.agents[index]
            .view
            .read(cx)
            .snapshot
            .task_title()
            .unwrap_or_else(|| crate::agent_list::session_name(index))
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
            .tooltip(texts::close_agent())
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
