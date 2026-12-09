/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 10:05:00.000000
+ Revised: 	2026/12/02 16:35:33.676506
*/

//! Creating each component entity from the shared base: the shell, the project and the agents,
//! in the order the shell always used.

mod agents;
mod project;
mod shell;

use super::{AgentSetup, Base, Components};
use crate::{
    agent_list::{AccountsSection, AgentList, ConversationPane},
    changes::ChangesView,
    code_view::CodeView,
    explorer::Explorer,
    project_model::ProjectModel,
    workspace::Workspace,
};
use gpui::{Context, Entity};

/// The components that show the open project: its tree, its editors and its changes.
struct ProjectViews {
    project_model: Entity<ProjectModel>,
    code_view: Entity<CodeView>,
    code_view_2: Entity<CodeView>,
    explorer: Entity<Explorer>,
    changes: Entity<ChangesView>,
}

/// The components that show the agents: their list, conversation and accounts.
struct AgentViews {
    agent_list: Entity<AgentList>,
    conversation: Entity<ConversationPane>,
    accounts: Entity<AccountsSection>,
}

/// Builds every component entity; the window connects them afterwards.
pub(super) fn build(base: &Base, setup: AgentSetup, cx: &mut Context<Workspace>) -> Components {
    let update_bar = shell::update_bar(base, cx);
    let terminal = shell::terminal(base, setup.environment.path.clone(), cx);
    let project = project::build(base, cx);
    let agents = agents::build(base, setup.providers, setup.environment, cx);
    let orin_account = shell::orin_account(base, cx);
    let sections = shell::Sections {
        orin_account: &orin_account,
        accounts: &agents.accounts,
    };
    let settings_page = shell::settings_page(base, sections, update_bar.clone(), cx);
    Components {
        update_bar,
        terminal,
        project_model: project.project_model,
        code_view: project.code_view,
        code_view_2: project.code_view_2,
        explorer: project.explorer,
        agent_list: agents.agent_list,
        conversation: agents.conversation,
        changes: project.changes,
        settings_page,
        accounts: agents.accounts,
        orin_account,
    }
}
