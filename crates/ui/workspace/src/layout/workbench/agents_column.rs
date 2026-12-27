/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 16:03:25.045972
+ Revised: 	2026/12/27 04:09:33.313276
*/

//! Workbench's agents column: one tab per agent and +, then the selected agent's conversation
//! with its composer at the bottom.

use super::super::{
    project_strip::tab_bar,
    regions::NEW_AGENT_ID,
    tab_look::{TAB_PADDING, TabState, status_dot, strip_tab_box, tab_name},
    tab_strip::StripTab,
};
use crate::{
    agent_list::session_name,
    agent_view::status_color,
    assets::Icon,
    controls::{ControlSpec, Emphasis, hint, measured},
    keymap,
    layout::press_row,
    menus::{Menu, MenuPress},
    regions::RegionParts,
    shared::SharedAccess,
    texts::tabs as texts,
    theme,
    workspace::Workspace,
};
use gpui::{AnyElement, Context, SharedString, Window, div, prelude::*};

impl Workspace {
    pub fn agents_column_parts(&self, cx: &Context<Self>) -> RegionParts {
        let list = self.agent_list.read(cx);
        let selected = list.selected_session(cx);
        let tabs = (0..list.project_count())
            .map(|index| self.agent_tab(index, TabState::from(selected == Some(index)), cx))
            .collect();
        let sessions = vec![
            self.tab_strips.agents.row("agent-tabs", tabs),
            self.new_agent_tab(cx),
            self.history_button(crate::layout::WORKBENCH_HISTORY_ID, cx),
        ];
        let conversation = self.conversation.clone().into_any_element();
        let (header, body) = match self.project_tabs(cx) {
            Some(projects) => (vec![projects], under_tabs(sessions, conversation)),
            None => (sessions, conversation),
        };
        RegionParts {
            header,
            body,
            panel_ground: false,
        }
    }

    fn agent_tab(&self, index: usize, open: TabState, cx: &Context<Self>) -> StripTab {
        let list = self.agent_list.read(cx);
        let tab = &list.agents[index];
        let snapshot = &tab.view.read(cx).snapshot;
        let id = format!("agent-tab-{index}");
        let title = snapshot
            .task_title()
            .unwrap_or_else(|| texts::no_task().to_owned());
        let key = id.clone();
        let element = strip_tab_box(SharedString::from(id.clone()), open)
            .tooltip(hint(title))
            .child(status_dot(status_color(snapshot.status)))
            .child(tab_name(session_name(index), open))
            .child(measured(id, !self.closing(cx), &self.controls));
        let element = press_row(element, TAB_PADDING, cx, select_agent(index));
        StripTab {
            key,
            state: open,
            element: element.into_any_element(),
        }
    }

    fn new_agent_tab(&self, cx: &Context<Self>) -> AnyElement {
        ControlSpec::new(NEW_AGENT_ID, &self.controls, cx)
            .enabled(!self.closing(cx))
            .emphasis(Emphasis::Ghost)
            .tooltip(keymap::with_keys(texts::start_an_agent(), "new_agent", cx))
            .icon(Icon::Plus, |view, window, cx| {
                view.toggle_menu(MenuPress::new(Menu::NewAgent, NEW_AGENT_ID), window, cx)
            })
    }
}

/// The press that shows the agent at `index` in its tab, and focuses its composer.
/// The conversation under its project's session tabs, when the header has the projects'.
fn under_tabs(sessions: Vec<AnyElement>, conversation: AnyElement) -> AnyElement {
    let conversation = div().flex().flex_1().min_h_0().w_full().child(conversation);
    theme::column()
        .size_full()
        .child(tab_bar().children(sessions))
        .child(conversation)
        .into_any_element()
}

fn select_agent(
    index: usize,
) -> impl Fn(&mut Workspace, &mut Window, &mut Context<Workspace>) + 'static {
    move |view, window, cx| {
        view.agent_list
            .update(cx, |list, cx| list.select(index, cx));
        view.agent_list.read(cx).focus_selected(window, cx);
    }
}
