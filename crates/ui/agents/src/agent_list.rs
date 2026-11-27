// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 12:23:28.196850
//+ Revised: 	2026/11/26 15:30:44.201236
// -----------------------------------------------------------------------------

//! The agents: every running session, the agents on offer, their sign-ins, and which session is
//! shown. Each session's conversation is an [`AgentView`] of its own, so a layout can place it in
//! a column, a tab or a tile.
//!
//! The shell tells the list where agents start ([`AgentList::set_folder`]); the list asks the
//! shell, through [`AgentListEvent`], for what belongs to the window around it.

mod accounts;
mod accounts_section;
mod conversation;
#[cfg(all(test, feature = "test-support"))]
mod draft_tests;
mod options;
mod order;
mod preferences;
mod pulse;
#[cfg(all(test, feature = "test-support"))]
mod session_tests;
mod session_work;
mod sessions;
#[cfg(all(test, feature = "test-support"))]
mod tests;
mod types;
mod view;

pub use accounts_section::{AccountsEvent, AccountsSection};
pub use conversation::ConversationPane;
pub use order::display_order;
pub use sessions::{MAX_AGENT_SESSIONS, provider_id};
pub use types::{AgentListEvent, AgentStarted, AgentTab, OptionChoice, PendingOption, ProjectLoad};
pub use view::{not_installed, short_label};

use super::{
    controls::Controls,
    events::EventSender,
    shared::{Shared, SharedAccess},
    shell_data::{Menu, ShellFolder},
};
use gpui::{App, Entity, EventEmitter};
use orin_agents::{
    AgentSession, Provider, ProviderStatus,
    accounts::{Account, Environment},
};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

pub struct AgentList {
    shared: Entity<Shared>,
    controls: Controls,
    sender: EventSender,
    pub agents: Vec<AgentTab>,
    pub providers: Vec<(Provider, ProviderStatus)>,
    /// An agent is being started.
    pub launching: bool,
    /// Under the test driver, the fixture that stands in for Claude.
    pub test_agent: Option<PathBuf>,
    /// Agent sign-in status; `None` until checked.
    pub accounts: Option<Vec<Account>>,
    pub accounts_checking: bool,
    /// The sign-ins were forgotten while a check ran, so its answer is from before and is
    /// checked again.
    accounts_stale: bool,
    /// The environment agents and their CLIs run in, with the user's tool folders on `PATH`.
    pub environment: Environment,
    /// Where agents start; `None` without a project.
    folder: Option<ShellFolder>,
    /// Whether the project is loading, so nothing can start yet.
    load: ProjectLoad,
    /// The menu open in the window, so its chip shows as pressed.
    open_menu: Option<Menu>,
    /// The working dots' pulse timer, running while a session works.
    pulse: pulse::Pulse,
    /// When the list was last drawn, so the pulse needn't ask for a frame another part of the
    /// window is about to draw anyway.
    drawn: Option<std::time::Instant>,
    /// How far the list is scrolled.
    scroll: gpui::ScrollHandle,
}

impl EventEmitter<AgentListEvent> for AgentList {}

impl SharedAccess for AgentList {
    fn shared(&self) -> &Entity<Shared> {
        &self.shared
    }
}

/// What an agent list is built from, gathered so the constructor takes one value.
pub struct AgentListParts {
    pub shared: Entity<Shared>,
    pub controls: Controls,
    pub sender: EventSender,
    pub providers: Vec<(Provider, ProviderStatus)>,
    pub environment: Environment,
}

impl AgentList {
    /// A list with no sessions, no folder, and nothing checked yet.
    pub fn new(parts: AgentListParts) -> Self {
        Self {
            shared: parts.shared,
            controls: parts.controls,
            sender: parts.sender,
            agents: Vec::new(),
            providers: parts.providers,
            launching: false,
            test_agent: None,
            accounts: None,
            accounts_checking: false,
            accounts_stale: false,
            environment: parts.environment,
            folder: None,
            load: ProjectLoad::Ready,
            open_menu: None,
            pulse: None,
            drawn: None,
            scroll: Default::default(),
        }
    }

    /// Where agents start from now on; `None` once the project is closed.
    pub fn set_folder(&mut self, folder: Option<ShellFolder>) {
        self.folder = folder;
    }

    pub fn set_loading(&mut self, load: ProjectLoad) {
        self.load = load;
    }

    pub fn set_open_menu(&mut self, menu: Option<Menu>) {
        self.open_menu = menu;
    }

    /// The session shown: the remembered one, or the last when that one has closed.
    pub fn selected_session(&self, cx: &App) -> Option<usize> {
        let last = self.agents.len().checked_sub(1)?;
        Some(self.settings(cx).active_session.min(last))
    }

    pub fn select(&mut self, index: usize, cx: &mut gpui::Context<Self>) {
        self.edit_settings(cx, |settings| settings.active_session = index);
        cx.notify();
    }

    /// Whether any agent is in the middle of a turn.
    pub fn busy(&self, cx: &App) -> bool {
        self.agents
            .iter()
            .any(|tab| tab.view.read(cx).snapshot.is_busy())
    }

    pub fn can_launch(&self, provider: Provider, cx: &App) -> bool {
        self.launch_block(provider, cx).is_none()
    }

    /// Why `provider` can't start now, in words for its greyed-out button; `None` when it can.
    pub fn launch_block(&self, provider: Provider, cx: &App) -> Option<String> {
        let installed = self
            .providers
            .iter()
            .any(|(kind, status)| *kind == provider && status.available);
        let blocks = [
            (!installed, not_installed(provider)),
            (self.closing(cx), "Orin is closing".to_owned()),
            (self.folder.is_none(), "Open a project first".to_owned()),
            (
                self.load == ProjectLoad::Loading,
                "The project is still opening".to_owned(),
            ),
            (self.launching, "Another agent is starting".to_owned()),
            (
                self.agents.len() >= MAX_AGENT_SESSIONS,
                format!("{MAX_AGENT_SESSIONS} agents are open, the most at once. Close one first"),
            ),
        ];
        blocks
            .into_iter()
            .find_map(|(blocked, reason)| blocked.then_some(reason))
    }

    /// Hand every session over to be stopped with the project it belonged to.
    pub fn detach(&mut self) -> Vec<Arc<Mutex<AgentSession>>> {
        std::mem::take(&mut self.agents)
            .into_iter()
            .map(|tab| tab.session)
            .collect()
    }

    pub fn sessions(&self) -> Vec<Arc<Mutex<AgentSession>>> {
        self.agents.iter().map(|tab| tab.session.clone()).collect()
    }
}
