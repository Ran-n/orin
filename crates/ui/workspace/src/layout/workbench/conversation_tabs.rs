/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 16:03:25.235901
+ Revised: 	2026/12/27 04:09:33.595820
*/

//! Workbench's "Tabs in the editor": each agent's conversation opens as an editor tab beside the
//! file tabs. Selecting an agent opens or shows its tab; opening a file shows the file again;
//! closing a conversation tab doesn't stop the agent.

use super::super::tab_look::{TAB_PADDING, TabState, status_dot, strip_tab_box, tab_name};
use super::super::tab_strip::StripTab;
use crate::{
    agent_list::{rename::rename_element, session_name, unread::unread_dot},
    agent_view::status_color,
    assets::Icon,
    controls::{ControlSpec, hint, measured},
    layout::{agent_tab_menu, press_row},
    shared::SharedAccess,
    shell_data::RenameSpot,
    texts::tabs as texts,
    workspace::Workspace,
};
use gpui::{AnyElement, App, Context, EntityId, MouseButton, SharedString, Window, prelude::*};
use orin_settings::AgentsPlacement;

/// The conversation tabs open this run (sessions aren't kept across a restart).
#[derive(Debug, Default)]
pub struct ConversationTabs {
    pub open: Vec<EntityId>,
    /// The editor shows the selected agent's conversation rather than the open file.
    pub showing: bool,
    /// The selection last seen while conversations were editor tabs, so only a new one opens a
    /// tab.
    followed_agent: Option<EntityId>,
    /// The selected agent's message box has the keyboard, and had it a frame before.
    composer_focused: bool,
    composer_had_focus: bool,
}

impl Workspace {
    pub fn editor_tabs_mode(&self, cx: &App) -> bool {
        self.has_editor(cx)
            && self.settings(cx).layout.workbench.agents_as == AgentsPlacement::EditorTabs
    }

    /// The selected session's view, if one is selected.
    pub fn selected_agent(&self, cx: &App) -> Option<EntityId> {
        let list = self.agent_list.read(cx);
        list.selected_session(cx)
            .map(|index| list.agents[index].view.entity_id())
    }

    /// Open the newly selected agent's tab. Outside editor tabs nothing is followed, so turning
    /// them on opens the tab of the agent selected then.
    pub fn follow_editor_tabs(&mut self, cx: &mut Context<Self>) {
        let agent = self
            .selected_agent(cx)
            .filter(|_| self.editor_tabs_mode(cx));
        if agent != self.conversation_tabs.followed_agent {
            self.conversation_tabs.followed_agent = agent;
            if agent.is_some() {
                self.show_selected_conversation(cx);
            }
        }
    }

    /// Show the selected agent's conversation in the editor, opening its tab first.
    pub fn show_selected_conversation(&mut self, cx: &mut Context<Self>) {
        let Some(agent) = self.selected_agent(cx) else {
            return;
        };
        let tabs = &mut self.conversation_tabs;
        if !tabs.open.contains(&agent) {
            tabs.open.push(agent);
        }
        tabs.showing = true;
        cx.notify();
    }

    /// Note, as each frame is drawn, whether the selected agent's message box has the keyboard.
    pub fn note_composer_focus(&mut self, window: &Window, cx: &App) {
        let list = self.agent_list.read(cx);
        let focused = list.selected_session(cx).is_some_and(|index| {
            let composer = &list.agents[index].view.read(cx).composer;
            composer.read(cx).focus.is_focused(window)
        });
        let tabs = &mut self.conversation_tabs;
        tabs.composer_had_focus = std::mem::replace(&mut tabs.composer_focused, focused);
    }

    /// What had the keyboard is no longer drawn, so the window takes it; but a message box that
    /// was just given it belongs to a conversation asked for (its agent's row was pressed) and
    /// not shown, because its tab was closed, a file covers it or its region is hidden: show that
    /// instead. Settings covers all of it and keeps the keyboard to itself, whichever of the two
    /// listens last.
    pub fn take_lost_keyboard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let page = self.settings_page.read(cx);
        if page.is_open(cx) {
            window.focus(&page.focus);
            return;
        }
        let tabs = &mut self.conversation_tabs;
        let asked_for = tabs.composer_focused && !tabs.composer_had_focus;
        if asked_for {
            cx.defer_in(window, |view, window, cx| {
                view.reveal_conversation(window, cx)
            });
            return;
        }
        self.conversation_tabs.composer_focused = false;
        window.focus(&self.focus);
    }

    /// Whether the editor shows a conversation instead of the open file.
    pub fn showing_conversation(&self, cx: &App) -> bool {
        self.editor_tabs_mode(cx)
            && self.conversation_tabs.showing
            && self
                .selected_agent(cx)
                .is_some_and(|agent| self.conversation_tabs.open.contains(&agent))
    }

    /// The conversation tabs, in the order they opened, for sessions still running.
    pub(super) fn conversation_tab_elements(&self, cx: &Context<Self>) -> Vec<StripTab> {
        self.open_conversations(cx)
            .into_iter()
            .map(|(index, _)| self.conversation_tab(index, cx))
            .collect()
    }

    /// The agents with a conversation tab and their places in the list, in the tabs' order.
    pub fn open_conversations(&self, cx: &App) -> Vec<(usize, EntityId)> {
        if !self.editor_tabs_mode(cx) {
            return Vec::new();
        }
        let agents = &self.agent_list.read(cx).agents;
        let place = |agent: &EntityId| {
            let index = agents
                .iter()
                .position(|tab| tab.view.entity_id() == *agent)?;
            Some((index, *agent))
        };
        let open = self.conversation_tabs.open.iter();
        open.filter_map(place).collect()
    }

    /// Show the conversation tab of `agent`, with the keyboard in its message box.
    pub fn show_conversation_of(
        &mut self,
        agent: EntityId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let open = self.open_conversations(cx);
        if let Some((index, _)) = open.into_iter().find(|(_, of)| *of == agent) {
            self.show_conversation_at(index, window, cx);
        }
    }

    /// Show the conversation of the agent at `index` in the editor.
    fn show_conversation_at(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.agent_list
            .update(cx, |list, cx| list.select(index, cx));
        self.conversation_tabs.showing = true;
        self.agent_list.read(cx).focus_selected(window, cx);
        cx.notify();
    }

    /// Close `agent`'s conversation tab; the agent keeps running.
    pub fn close_conversation_tab(&mut self, agent: EntityId, cx: &mut Context<Self>) {
        self.conversation_tabs.open.retain(|open| *open != agent);
        cx.notify();
    }

    fn conversation_tab(&self, index: usize, cx: &Context<Self>) -> StripTab {
        let list = self.agent_list.read(cx);
        let tab = &list.agents[index];
        let agent = tab.view.entity_id();
        let snapshot = &tab.view.read(cx).snapshot;
        let open =
            TabState::from(self.showing_conversation(cx) && self.selected_agent(cx) == Some(agent));
        let id = format!("conversation-tab-{index}");
        let title = snapshot
            .task_title()
            .unwrap_or_else(|| texts::no_task().to_owned());
        // The user's own name for the session, else its place ("Orin 2").
        let label = snapshot
            .title
            .clone()
            .unwrap_or_else(|| session_name(index));
        let key = id.clone();
        let field = list.rename_field(index, RenameSpot::Tab);
        let renaming = field.is_some();
        let name = match field {
            Some(field) => rename_element(&self.agent_list, field),
            None => tab_name(label, open).into_any_element(),
        };
        let element = strip_tab_box(SharedString::from(id.clone()), open)
            .tooltip(hint(title))
            .child(status_dot(status_color(snapshot.status)))
            .children(list.is_unread(index).then(unread_dot))
            .child(name)
            .child(self.close_conversation_button(index, agent, cx))
            .child(measured(id.clone(), !self.closing(cx), &self.controls));
        let element = if renaming {
            element
        } else {
            let menu = agent_tab_menu(index, id, cx);
            press_row(element, TAB_PADDING, cx, select_conversation(index))
                .on_mouse_down(MouseButton::Right, menu)
        };
        StripTab {
            key,
            state: open,
            element: element.into_any_element(),
        }
    }

    fn close_conversation_button(
        &self,
        index: usize,
        agent: EntityId,
        cx: &Context<Self>,
    ) -> AnyElement {
        ControlSpec::new(
            format!("close-conversation-tab-{index}"),
            &self.controls,
            cx,
        )
        .single_press()
        .enabled(!self.closing(cx))
        .tooltip(texts::close_agent())
        .icon(Icon::Close, move |view, _, cx| {
            cx.stop_propagation();
            view.close_conversation_tab(agent, cx);
        })
    }
}

/// The press that shows the conversation of the agent at `index` in the editor.
fn select_conversation(
    index: usize,
) -> impl Fn(&mut Workspace, &mut Window, &mut Context<Workspace>) + 'static {
    move |view, window, cx| view.show_conversation_at(index, window, cx)
}
