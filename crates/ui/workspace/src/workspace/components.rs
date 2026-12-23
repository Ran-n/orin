/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 12:23:30.115484
+ Revised: 	2026/12/23 17:25:59.000124
*/

//! What the shell tells its components about the window, and what it does when they ask.

use super::{Workspace, chats::WindowPress};
use crate::{
    agent_list::{AccountsEvent, AgentListEvent, ProjectLoad},
    menus::Menu,
    terminal_panel::ShellFolder,
};
use gpui::{Context, Window};
use orin_settings::{RegionId, SettingsSection};

impl Workspace {
    /// Start a sign-in in the terminal (closing the page), or give shells the new tool path.
    pub(super) fn accounts_event(
        &mut self,
        event: &AccountsEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            AccountsEvent::SignIn(line) => self.run_sign_in(line, window, cx),
            AccountsEvent::ToolPath(path) => {
                let path = path.clone();
                self.terminal
                    .update(cx, |terminal, _| terminal.set_tool_path(path));
            }
        }
    }

    /// Runs the sign-in command in the terminal, after closing the Settings page.
    fn run_sign_in(&mut self, line: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.leave_page(window, cx);
        self.show_region(RegionId::Terminal, cx);
        let line = line.to_owned();
        self.terminal
            .update(cx, |terminal, cx| terminal.run_command(line, window, cx));
        self.changed(cx);
    }

    /// Tell the Changes tab which agent is selected and the files it reported.
    pub(crate) fn sync_selected_agent(&mut self, cx: &mut Context<Self>) {
        let list = self.agent_list.read(cx);
        let agent = list.selected_session(cx).map(|selected| {
            let view = &list.agents[selected].view;
            super::review::selected_agent(view.entity_id(), view.read(cx))
        });
        self.changes
            .update(cx, |changes, cx| changes.set_agent(agent, cx));
    }

    /// Tell the terminal and the agents where they start: the open folder, for this project; and
    /// every component whether there is one.
    pub(crate) fn sync_project_folder(&mut self, cx: &mut Context<Self>) {
        let model = self.project_model.read(cx);
        let folder = model.root().map(|root| ShellFolder {
            root: root.to_owned(),
            generation: model.generation,
        });
        self.shared.as_mut(cx).folder_open = folder.is_some();
        self.accounts
            .update(cx, |accounts, _| accounts.set_folder(folder.as_ref()));
        let agents = folder.clone();
        self.terminal
            .update(cx, |terminal, _| terminal.set_folder(folder));
        self.agent_list
            .update(cx, |list, cx| list.open_folder(agents, cx));
    }

    pub fn open_settings(
        &mut self,
        section: SettingsSection,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.settings_page
            .update(cx, |page, cx| page.open(section, window, cx));
    }

    /// A project is (or is no longer) being opened or closed, so no agent can start meanwhile.
    pub(crate) fn set_loading(&mut self, load: ProjectLoad, cx: &mut Context<Self>) {
        self.project_model.update(cx, |model, cx| {
            model.loading = load == ProjectLoad::Loading;
            cx.notify();
        });
        self.agent_list.update(cx, |list, _| list.set_loading(load));
    }

    /// Mirror the open menu into the components that show its button as pressed.
    pub(crate) fn show_open_menu(&mut self, menu: Option<Menu>, cx: &mut Context<Self>) {
        self.agent_list.update(cx, |list, cx| {
            list.set_open_menu(menu);
            cx.notify();
        });
    }

    pub(super) fn agent_list_event(
        &mut self,
        event: &AgentListEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            AgentListEvent::Shown => {
                self.show_region(RegionId::Agents, cx);
                self.changed(cx);
            }
            AgentListEvent::Closed(session) => self
                .changes
                .update(cx, |changes, _| changes.forget_session(*session)),
            AgentListEvent::OpenFile(path) => self.select_file(path.clone(), cx),
            AgentListEvent::ReviewChange(path) => self.review_change(path.clone(), cx),
            AgentListEvent::ToggleMenu {
                menu,
                anchor,
                window: pressed,
            } => {
                let press = WindowPress {
                    menu,
                    anchor,
                    window: *pressed,
                };
                self.toggle_menu_in(press, window, cx)
            }
            AgentListEvent::OpenSettings(section) => self.open_settings(*section, window, cx),
            AgentListEvent::ChatStarted(folder) => self.chat_started(folder.clone(), cx),
            AgentListEvent::ChatEnded(folder) => self.chat_ended(folder, cx),
            AgentListEvent::ShowProject(path) => self.open_project(path.clone(), cx),
            AgentListEvent::CloseProject(path) => self.close_project_at(path, cx),
            AgentListEvent::ShowChat(folder) => self.show_chat(folder, cx),
            AgentListEvent::UndoChange { session, undo } => {
                self.undo_one_change(*session, undo.clone(), cx)
            }
            // The file and what the agent's edits still undo changed: Changes reads both again.
            AgentListEvent::SaveBeforeSend(session) => self.save_before_send(*session, cx),
            AgentListEvent::Reverted(_) => {
                self.sync_selected_agent(cx);
                self.changes
                    .update(cx, |changes, cx| changes.change_undone(cx));
            }
        }
    }
}
