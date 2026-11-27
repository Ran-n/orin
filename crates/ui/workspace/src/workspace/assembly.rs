// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 12:23:30.052951
//+ Revised: 	2026/11/21 19:21:56.793722
// -----------------------------------------------------------------------------

//! Building the window's components and connecting them to the shell: each one redraws the
//! window when it changes, and the few that ask the window for something are subscribed to.

mod connect;
mod entities;

use super::Workspace;
use crate::{
    agent_list::{AccountsSection, AgentList, ConversationPane},
    changes::ChangesView,
    code_view::CodeView,
    controls::Controls,
    events::EventSender,
    explorer::Explorer,
    project_model::ProjectModel,
    settings_page::SettingsPage,
    shared::Shared,
    terminal_panel::TerminalPanel,
    update_actions::UpdateBar,
};
use gpui::{Context, Entity, FocusHandle, Window};
use orin_agents::{Provider, ProviderStatus, accounts::Environment};

/// What every component is built from.
pub(super) struct Base {
    pub shared: Entity<Shared>,
    pub controls: Controls,
    pub sender: EventSender,
    pub test_driver: bool,
    /// The file this run logs to, for Settings › About.
    pub log_path: Option<std::path::PathBuf>,
    pub focus: FocusHandle,
}

/// What the agents are built from: the agents found on this machine and the environment
/// they sign in with.
pub(super) struct AgentSetup {
    pub providers: Vec<(Provider, ProviderStatus)>,
    pub environment: Environment,
}

pub(super) struct Components {
    pub update_bar: Entity<UpdateBar>,
    pub terminal: Entity<TerminalPanel>,
    pub project_model: Entity<ProjectModel>,
    pub code_view: Entity<CodeView>,
    pub code_view_2: Entity<CodeView>,
    pub explorer: Entity<Explorer>,
    pub agent_list: Entity<AgentList>,
    pub conversation: Entity<ConversationPane>,
    pub changes: Entity<ChangesView>,
    pub settings_page: Entity<SettingsPage>,
    pub accounts: Entity<AccountsSection>,
}

impl Workspace {
    pub(super) fn build_components(
        base: &Base,
        agents: AgentSetup,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Components {
        let components = entities::build(base, agents, cx);
        Self::connect(&components, window, cx);
        components
    }
}
