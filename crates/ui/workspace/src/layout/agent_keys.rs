/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 14:19:29.643898
+ Revised: 	2026/12/23 17:25:55.626272
*/

//! Agent shortcuts: Ctrl+N starts Orin (or opens + New agent to say why it can't), Ctrl+Shift+N
//! starts a chat in its own window, Ctrl+1 … Ctrl+9 select a row as listed (opening
//! its tab where agents have tabs), Ctrl+J goes to the next agent that needs you, and
//! Ctrl+Shift+A shows Mission control's All agents, and Ctrl+Shift+T reopens the session closed
//! last. None of them takes the keyboard from the composer.

use super::super::{
    NewAgent, NewChat, NextAgentNeedingYou, ReopenClosedSession, SelectAgent1, SelectAgent2,
    SelectAgent3, SelectAgent4, SelectAgent5, SelectAgent6, SelectAgent7, SelectAgent8,
    SelectAgent9, ShowAllAgents,
};
use super::regions::NEW_AGENT_ID;
use crate::{
    agent_list::AgentList,
    menus::{Menu, MenuPress},
    regions::strategy,
    shared::SharedAccess,
    workspace::Workspace,
};
use gpui::{Action, Context, Div, Window, prelude::*};
use orin_settings::RegionId;

/// Binds the numbered action `A` to the agent at `position` in the agents list.
fn select_key<A: Action>(root: Div, cx: &mut Context<Workspace>, position: usize) -> Div {
    root.on_action(
        cx.listener(move |view, _: &A, window, cx| view.select_listed(position, window, cx)),
    )
}

impl Workspace {
    pub(super) fn agent_keys(root: Div, cx: &mut Context<Self>) -> Div {
        let root = root
            .on_action(cx.listener(|view, _: &NewAgent, window, cx| view.start_orin(window, cx)))
            .on_action(cx.listener(|view, _: &NewChat, _, cx| view.new_chat(cx)))
            .on_action(cx.listener(|view, _: &ReopenClosedSession, _, cx| {
                view.agent_list.update(cx, AgentList::reopen_last)
            }))
            .on_action(cx.listener(|view, _: &NextAgentNeedingYou, window, cx| {
                view.select_next_needing_you(window, cx)
            }))
            .on_action(cx.listener(|view, _: &ShowAllAgents, window, cx| {
                view.leave_page(window, cx);
                strategy(view.settings(cx).layout.kind).show_all_agents(view, cx);
            }));
        Self::composer_keys(Self::select_keys(root, cx), cx)
    }

    fn select_keys(root: Div, cx: &mut Context<Self>) -> Div {
        let root = select_key::<SelectAgent1>(root, cx, 0);
        let root = select_key::<SelectAgent2>(root, cx, 1);
        let root = select_key::<SelectAgent3>(root, cx, 2);
        let root = select_key::<SelectAgent4>(root, cx, 3);
        let root = select_key::<SelectAgent5>(root, cx, 4);
        let root = select_key::<SelectAgent6>(root, cx, 5);
        let root = select_key::<SelectAgent7>(root, cx, 6);
        let root = select_key::<SelectAgent8>(root, cx, 7);
        select_key::<SelectAgent9>(root, cx, 8)
    }

    fn select_listed(&mut self, position: usize, window: &mut Window, cx: &mut Context<Self>) {
        if position >= self.agent_list.read(cx).project_count() {
            return;
        }
        self.agent_list
            .update(cx, |list, cx| list.select_listed(position, cx));
        self.show_selected_agent(window, cx);
    }

    fn select_next_needing_you(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.agent_list.read(cx).needing_you(cx) == 0 {
            return;
        }
        if let Some(project) = self.project_needing_you_next(cx) {
            self.leave_page(window, cx);
            return self.open_project(project, cx);
        }
        self.agent_list
            .update(cx, AgentList::select_next_needing_you);
        self.show_selected_agent(window, cx);
    }

    /// Show the agent a shortcut just selected, where the layout shows conversations, and put
    /// the keyboard in its message box.
    pub(super) fn show_selected_agent(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.leave_page(window, cx);
        self.reveal_conversation(window, cx);
        self.focus_selected_composer(window, cx);
    }

    /// Bring the selected agent's conversation on screen: its tab, where agents or the editor
    /// have them, and the region it is in, out of wide review or from where it was hidden.
    pub(super) fn reveal_conversation(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.editor_tabs_mode(cx) {
            return self.show_selected_conversation(cx);
        }
        if self.opens_agent_tabs(cx) {
            self.show_selected_tab(cx);
        }
        let region = if self.has_region(RegionId::Conversation, cx) {
            RegionId::Conversation
        } else {
            RegionId::Agents
        };
        if !self.region_drawn(region, window, cx) {
            self.show_region(region, cx);
        }
    }

    fn opens_agent_tabs(&self, cx: &Context<Self>) -> bool {
        strategy(self.settings(cx).layout.kind).opens_agent_tabs()
    }

    fn focus_selected_composer(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.agent_list.read(cx).focus_selected(window, cx);
    }

    /// Start Orin at once; when it can't start, + New agent's menu shows why.
    fn start_orin(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let open = self.project_model.read(cx).project.is_some();
        if !open || self.agent_list.read(cx).orin_block(cx).is_some() {
            return self.open_new_agent_menu(window, cx);
        }
        self.leave_page(window, cx);
        self.agent_list.update(cx, AgentList::launch_orin);
    }

    /// Open + New agent's menu, first bringing the agents region back when it is hidden or a page
    /// covers it; the menu then opens once its button is on screen.
    fn open_new_agent_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Drawn, so + New agent's button is on screen.
        let drawn = self.region_drawn(RegionId::Agents, window, cx);
        if drawn && self.settings(cx).page.is_none() {
            self.toggle_menu(MenuPress::new(Menu::NewAgent, NEW_AGENT_ID), window, cx);
            return;
        }
        self.reveal_and_open_new_agent(window, cx);
    }

    /// Bring + New agent's button on screen as the layout places it, then open its menu.
    fn reveal_and_open_new_agent(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.project_model.read(cx).project.is_none() {
            tracing::debug!(target: "orin::desktop", "new agent needs an open project");
            return;
        }
        self.leave_page(window, cx);
        let anchor = strategy(self.settings(cx).layout.kind).reveal_new_agent(self, cx);
        self.changed(cx);
        // The region is drawn in the coming frame; its button is measured by the one after.
        cx.on_next_frame(window, move |_, window, cx| {
            cx.on_next_frame(window, move |view, window, cx| {
                view.toggle_menu(MenuPress::new(Menu::NewAgent, anchor), window, cx)
            })
        });
    }
}
