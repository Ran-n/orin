// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 10:05:00.000000
//+ Revised: 	2026/11/18 20:52:53.400348
// -----------------------------------------------------------------------------

//! The agents' components: the agent list that owns the sessions, the conversation pane that
//! shows the selected one, and the accounts section.

use super::AgentViews;
use crate::workspace::assembly::Base;
use crate::{
    agent_list::{AccountsSection, AgentList, AgentListParts, ConversationPane},
    workspace::Workspace,
};
use gpui::{AppContext, Context, Entity};
use orin_agents::{Provider, ProviderStatus, accounts::Environment};
use orin_process::launch::Discovery;

pub(super) fn build(
    base: &Base,
    providers: Vec<(Provider, ProviderStatus)>,
    environment: Environment,
    cx: &mut Context<Workspace>,
) -> AgentViews {
    let agent_list = agent_list(base, providers, environment, cx);
    let conversation = cx.new(|cx| ConversationPane::new(agent_list.clone(), cx));
    let discovery = if base.test_driver {
        Discovery::Skipped
    } else {
        Discovery::Installations
    };
    let accounts = cx.new(|cx| AccountsSection::new(agent_list.clone(), discovery, cx));
    AgentViews {
        agent_list,
        conversation,
        accounts,
    }
}

fn agent_list(
    base: &Base,
    providers: Vec<(Provider, ProviderStatus)>,
    environment: Environment,
    cx: &mut Context<Workspace>,
) -> Entity<AgentList> {
    cx.new(|_| {
        AgentList::new(AgentListParts {
            shared: base.shared.clone(),
            controls: base.controls.clone(),
            sender: base.sender.clone(),
            providers,
            environment,
        })
    })
}
