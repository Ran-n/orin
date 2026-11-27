// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 00:13:04.914654
//+ Revised: 	2026/11/24 11:25:46.203376
// -----------------------------------------------------------------------------

//! Settings › Accounts as a view of the agents group: each agent's sign-in, the check that asks
//! them again, and the folders searched for their tools. The Settings page shows it; the window
//! starts a sign-in in the terminal and gives the terminal the tool search path.

mod card;
mod sign_in;
#[cfg(all(test, feature = "test-support"))]
mod tests;
#[cfg(all(test, feature = "test-support"))]
mod tool_folder_tests;
mod tool_folders;

use super::AgentList;
use crate::{
    controls::Controls,
    shared::{Shared, SharedAccess},
    shell_data::ShellFolder,
    theme,
};
use gpui::{Context, Entity, EventEmitter, Window, prelude::*};
use orin_process::launch::Discovery;
use std::ffi::OsString;

/// What the Accounts section asks of the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AccountsEvent {
    /// Close the page, show the terminal and type this sign-in line into its shell.
    SignIn(String),
    /// The tool folders changed: shells search this path from now on.
    ToolPath(Option<OsString>),
}

pub struct AccountsSection {
    shared: Entity<Shared>,
    controls: Controls,
    agent_list: Entity<AgentList>,
    /// Whether the standard install places are searched for tools; the UI tests search only the
    /// given tool folders.
    discovery: Discovery,
    /// A project is open, so an agent's sign-in can run in its terminal.
    project_open: bool,
}

impl EventEmitter<AccountsEvent> for AccountsSection {}

impl SharedAccess for AccountsSection {
    fn shared(&self) -> &Entity<Shared> {
        &self.shared
    }
}

impl AccountsSection {
    pub fn new(
        agent_list: Entity<AgentList>,
        discovery: Discovery,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&agent_list, |_, _, cx| cx.notify()).detach();
        let (shared, controls) = {
            let list = agent_list.read(cx);
            (list.shared.clone(), list.controls.clone())
        };
        cx.observe(&shared, |_, _, cx| cx.notify()).detach();
        Self {
            shared,
            controls,
            agent_list,
            discovery,
            project_open: false,
        }
    }

    /// The project open now, if any: a sign-in runs in its terminal.
    pub fn set_folder(&mut self, folder: Option<&ShellFolder>) {
        self.project_open = folder.is_some();
    }
}

impl Render for AccountsSection {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The page's own spacing between settings, so the section reads as part of the page.
        theme::column()
            .w_full()
            .gap_5()
            .children(self.account_settings(cx))
    }
}
