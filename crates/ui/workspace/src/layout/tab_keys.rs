// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 21:12:55.279488
//+ Revised: 	2026/11/25 19:51:10.337165
// -----------------------------------------------------------------------------

//! Moving between the open tabs and closing one with keys. They act on the tabs of the editor
//! group in use, wherever the layout shows them, and only while it does. A tab reached from the
//! editor or the tabs takes the keyboard along.

use super::tab_strip::{DOCUMENT_TABS, FIRST_GROUP_TABS, SECOND_GROUP_TABS};
use crate::{
    CloseTab, NextTab, PreviousTab, code_view::CODE_CONTEXT, regions::TERMINAL_CONTEXT,
    shared::SharedAccess, workspace::Workspace,
};
use gpui::{App, Context, Div, EntityId, Window, prelude::*};
use orin_settings::RegionId;
use std::path::PathBuf;

/// Where the tabs and what they show are, as key contexts.
const TAB_CONTEXTS: [&str; 4] = [
    CODE_CONTEXT,
    DOCUMENT_TABS,
    FIRST_GROUP_TABS,
    SECOND_GROUP_TABS,
];

/// One of a group's tabs.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Tab {
    File(PathBuf),
    /// The conversation of this agent.
    Conversation(EntityId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Next,
    Previous,
}

/// The tab a step from the tab at `shown` reaches among `count`, round the ends; with none shown,
/// the one at the end it starts from.
fn stepped(shown: Option<usize>, count: usize, step: Step) -> Option<usize> {
    let last = count.checked_sub(1)?;
    Some(match (shown, step) {
        (None, Step::Next) => 0,
        (None, Step::Previous) => last,
        (Some(at), Step::Next) if at == last => 0,
        (Some(at), Step::Next) => at + 1,
        (Some(0), Step::Previous) => last,
        (Some(at), Step::Previous) => at - 1,
    })
}

/// Whether the shell has the keyboard, so a key it has its own use for is left to it.
pub(super) fn typing_in_terminal(window: &Window) -> bool {
    window
        .context_stack()
        .iter()
        .any(|context| context.contains(TERMINAL_CONTEXT))
}

impl Workspace {
    /// A key that finds nothing to act on goes to whatever has the keyboard.
    pub(super) fn tab_keys(root: Div, cx: &mut Context<Self>) -> Div {
        root.on_action(
            cx.listener(|view, _: &NextTab, window, cx| view.step_tab(Step::Next, window, cx)),
        )
        .on_action(cx.listener(|view, _: &PreviousTab, window, cx| {
            view.step_tab(Step::Previous, window, cx)
        }))
        .on_action(cx.listener(|view, _: &CloseTab, window, cx| view.close_shown_tab(window, cx)))
    }

    /// Whether the tabs are on screen, so a key never changes what can't be seen.
    fn tabs_on_screen(&self, window: &Window, cx: &App) -> bool {
        self.settings(cx).page.is_none()
            && (self.has_editor(cx) || self.region_drawn(RegionId::Documents, window, cx))
    }

    /// Whether the active group's file is on screen, and not behind a conversation.
    pub(super) fn file_on_screen(&self, window: &Window, cx: &App) -> bool {
        let covered = self.active_group(cx) == 0 && self.showing_conversation(cx);
        self.tabs_on_screen(window, cx) && !covered
    }

    /// The shell and an agent's message box have their own use for the keys that close a tab
    /// (Ctrl+W deletes a word), so while one has the keyboard it keeps them.
    fn typing_to_a_session(&self, window: &Window, cx: &App) -> bool {
        let agents = &self.agent_list.read(cx).agents;
        typing_in_terminal(window)
            || agents.iter().any(|agent| {
                let composer = &agent.view.read(cx).composer;
                composer.read(cx).focus.is_focused(window)
            })
    }

    /// Whether the keyboard goes along to the tab a key reaches: the tabs or what they show have
    /// it, or nothing does. The terminal, the tree and the agents column keep theirs.
    fn tabs_hold_keyboard(&self, window: &Window, cx: &App) -> bool {
        let contexts = window.context_stack();
        let held = |tabs: &&str| contexts.iter().any(|context| context.contains(tabs));
        self.focus.is_focused(window)
            || TAB_CONTEXTS.iter().any(held)
            || (self.showing_conversation(cx) && self.typing_to_shown_agent(window, cx))
    }

    fn typing_to_shown_agent(&self, window: &Window, cx: &App) -> bool {
        let shown = self.selected_agent(cx);
        let agents = &self.agent_list.read(cx).agents;
        agents
            .iter()
            .filter(|agent| Some(agent.view.entity_id()) == shown)
            .any(|agent| {
                let composer = &agent.view.read(cx).composer;
                composer.read(cx).focus.is_focused(window)
            })
    }

    /// The group's tabs in the order they are drawn.
    fn group_tabs(&self, group: usize, cx: &App) -> Vec<Tab> {
        let files = &self.settings(cx).layout.workbench.groups.tabs[group];
        let mut tabs: Vec<Tab> = files.iter().cloned().map(Tab::File).collect();
        if group == 0 {
            let conversations = self.open_conversations(cx);
            tabs.extend(
                conversations
                    .into_iter()
                    .map(|(_, agent)| Tab::Conversation(agent)),
            );
        }
        tabs
    }

    /// The tab whose file or conversation the group shows.
    fn shown_tab(&self, group: usize, cx: &App) -> Option<Tab> {
        if group == 0 && self.showing_conversation(cx) {
            return self.selected_agent(cx).map(Tab::Conversation);
        }
        self.settings(cx)
            .document_file(group)
            .cloned()
            .map(Tab::File)
    }

    fn step_tab(&mut self, step: Step, window: &mut Window, cx: &mut Context<Self>) {
        if self.closing(cx) || !self.tabs_on_screen(window, cx) {
            cx.propagate();
            return;
        }
        let group = self.active_group(cx);
        let tabs = self.group_tabs(group, cx);
        let shown = self.shown_tab(group, cx);
        let at = tabs.iter().position(|tab| Some(tab) == shown.as_ref());
        let Some(target) = stepped(at, tabs.len(), step) else {
            cx.propagate();
            return;
        };
        if Some(target) == at {
            return;
        }
        self.show_tab(group, tabs[target].clone(), (window, cx));
        cx.notify();
    }

    fn show_tab(
        &mut self,
        group: usize,
        tab: Tab,
        (window, cx): (&mut Window, &mut Context<Self>),
    ) {
        let before = window.focused(cx);
        let goes_along = self.tabs_hold_keyboard(window, cx);
        match tab {
            Tab::File(path) => {
                if self.open_in_group(group, path, cx) && goes_along {
                    self.code_view_for(group).read(cx).take_keyboard(window);
                }
            }
            Tab::Conversation(agent) => {
                // Its message box takes the keyboard.
                self.show_conversation_of(agent, window, cx);
                if let Some(before) = before.filter(|_| !goes_along) {
                    window.focus(&before);
                }
            }
        }
    }

    /// Close the tab shown, as its × does: refused while its file has unsaved edits.
    fn close_shown_tab(&mut self, window: &Window, cx: &mut Context<Self>) {
        let unavailable = self.closing(cx)
            || !self.tabs_on_screen(window, cx)
            || self.typing_to_a_session(window, cx);
        let group = self.active_group(cx);
        match self.shown_tab(group, cx).filter(|_| !unavailable) {
            Some(Tab::File(path)) => self.close_editor_tab(group, path, cx),
            Some(Tab::Conversation(agent)) => self.close_conversation_tab(agent, cx),
            None => cx.propagate(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Step, stepped};

    #[test]
    fn unit_steps_go_round_the_ends() {
        assert_eq!(stepped(Some(0), 3, Step::Next), Some(1));
        assert_eq!(stepped(Some(2), 3, Step::Next), Some(0));
        assert_eq!(stepped(Some(0), 3, Step::Previous), Some(2));
        assert_eq!(stepped(Some(2), 3, Step::Previous), Some(1));
        assert_eq!(stepped(Some(0), 1, Step::Next), Some(0), "the only one");
    }

    #[test]
    fn unit_with_none_shown_a_step_starts_at_its_end() {
        assert_eq!(stepped(None, 3, Step::Next), Some(0));
        assert_eq!(stepped(None, 3, Step::Previous), Some(2));
        assert_eq!(stepped(None, 0, Step::Next), None);
    }
}
