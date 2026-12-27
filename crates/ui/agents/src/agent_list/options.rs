/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 12:23:28.265585
+ Revised: 	2026/12/27 04:03:59.639096
*/

//! An agent's choices (model, effort, mode): setting them, and remembering the ones it takes.

use super::{AgentList, AgentTab, OptionChoice, PendingOption, provider_id};
use crate::shared::SharedAccess;
use gpui::Context;
use orin_agents::{AgentSnapshot, AgentStatus, OptionOutcome, OptionTicket};
use std::collections::BTreeMap;

/// A choice an agent confirmed: the agent's id, the option, and its value.
type Confirmed = (&'static str, String, String);

/// Whether a pending choice is still waiting. A choice the agent took is added to
/// `confirmed`; one it refused is dropped, so a model a plan doesn't include isn't tried
/// again in every new session.
fn still_pending(
    pending: &PendingOption,
    snapshot: &AgentSnapshot,
    provider: &'static str,
    confirmed: &mut Vec<Confirmed>,
) -> bool {
    match snapshot.option_outcome(pending.ticket) {
        Some(OptionOutcome::Taken) => {
            confirmed.push((provider, pending.option.clone(), pending.value.clone()));
            false
        }
        Some(OptionOutcome::Refused) => {
            tracing::info!(target: "orin::agents", option = %pending.option, "agent refused the choice; it is not remembered");
            false
        }
        // A session that has ended never answers.
        None => !matches!(snapshot.status, AgentStatus::Failed | AgentStatus::Stopped),
    }
}

/// Send one option choice to the session, which the caller reports on.
fn send_option(tab: &AgentTab, choice: OptionChoice) -> anyhow::Result<OptionTicket> {
    let session = tab
        .session
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
    session.set_config_option(choice.option, choice.value)
}

/// Make the choice pending, replacing any earlier choice of the same option.
fn queue_pending(tab: &mut AgentTab, choice: OptionChoice, ticket: OptionTicket) {
    tab.pending_options
        .retain(|pending| pending.option != choice.option);
    tab.pending_options.push(PendingOption {
        option: choice.option.to_owned(),
        value: choice.value.to_owned(),
        ticket,
    });
}

impl AgentList {
    /// Send each newly ready session the next of the agent's remembered choices it offers.
    pub(super) fn apply_preferences(&mut self, cx: &mut Context<Self>) {
        self.remember_confirmed_options(cx);
        let remembered = &self.shared.read(cx).settings.agent_options;
        let nothing = BTreeMap::new();
        for tab in &mut self.agents {
            let snapshot = &tab.view.read(cx).snapshot;
            let saved = remembered
                .get(provider_id(tab.provider))
                .unwrap_or(&nothing);
            let Some(next) = tab.preferences.next(snapshot, saved) else {
                continue;
            };
            let choice = OptionChoice {
                option: &next.option,
                value: &next.value,
            };
            match send_option(tab, choice) {
                Ok(ticket) => {
                    tab.preferences.sent(ticket);
                    // The user's own choice is remembered once taken, as one made in the menu is.
                    if tab.preferences.is_wanted(&next) {
                        queue_pending(tab, choice, ticket);
                    }
                }
                Err(error) => {
                    tracing::warn!(target: "orin::agents", %error, option = next.option, "remembered agent option was not applied");
                }
            }
        }
    }

    /// Remember choices the agent has taken; forget ones it refused.
    fn remember_confirmed_options(&mut self, cx: &mut Context<Self>) {
        let confirmed = self.take_confirmed_options(cx);
        if confirmed.is_empty() {
            return;
        }
        self.edit_settings(cx, |settings| {
            for (provider, option, value) in confirmed {
                let remembered = settings.agent_options.entry(provider.to_owned());
                remembered.or_default().insert(option, value);
            }
        });
        cx.notify();
    }

    /// Pending choices the agents have taken are confirmed for remembering; refused ones are
    /// dropped.
    fn take_confirmed_options(&mut self, cx: &Context<Self>) -> Vec<Confirmed> {
        let mut confirmed = Vec::new();
        for tab in &mut self.agents {
            if tab.pending_options.is_empty() {
                continue;
            }
            let snapshot = &tab.view.read(cx).snapshot;
            let provider = provider_id(tab.provider);
            tab.pending_options
                .retain(|pending| still_pending(pending, snapshot, provider, &mut confirmed));
        }
        confirmed
    }

    /// Set an option of the session at `index`; it is remembered for that agent once taken.
    pub fn set_option(&mut self, index: usize, choice: OptionChoice, cx: &mut Context<Self>) {
        let Some(tab) = self.agents.get_mut(index) else {
            return;
        };
        match send_option(tab, choice) {
            Ok(ticket) => queue_pending(tab, choice, ticket),
            Err(error) => {
                let option = choice.option;
                tracing::warn!(target: "orin::agents", %error, option, "agent option could not be changed");
                self.fail(orin_agents::sentence(&error), cx);
            }
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::{Confirmed, PendingOption, still_pending};
    use orin_agents::{
        AgentSnapshot, AgentStatus, OptionOutcome, OptionResult, OptionTicket, Provider,
    };

    const REFUSAL: &str = "This request is not available.";

    fn pending(ticket: u64) -> PendingOption {
        PendingOption {
            option: "model".into(),
            value: "large".into(),
            ticket: OptionTicket(ticket),
        }
    }

    fn answered(ticket: u64, outcome: OptionOutcome) -> AgentSnapshot {
        let mut snapshot = AgentSnapshot::new(Provider::Claude);
        snapshot.status = AgentStatus::Ready;
        snapshot.error = Some(REFUSAL.into());
        snapshot.option_results.push(OptionResult {
            ticket: OptionTicket(ticket),
            outcome,
        });
        snapshot
    }

    /// Whether the choice still waits, and what was confirmed.
    fn check(pending: &PendingOption, snapshot: &AgentSnapshot) -> (bool, Vec<Confirmed>) {
        let mut confirmed = Vec::new();
        let waits = still_pending(pending, snapshot, "claude", &mut confirmed);
        (waits, confirmed)
    }

    #[test]
    fn regression_a_second_refusal_that_reads_the_same_still_ends_the_choice() {
        // The session's error doesn't change between two refusals, so the second waited forever.
        let snapshot = answered(2, OptionOutcome::Refused);
        assert_eq!(check(&pending(2), &snapshot), (false, Vec::new()));
    }

    #[test]
    fn regression_an_unrelated_error_neither_refuses_nor_forgets_a_choice() {
        let mut snapshot = answered(1, OptionOutcome::Refused);
        assert_eq!(check(&pending(2), &snapshot), (true, Vec::new()));
        snapshot.option_results.push(OptionResult {
            ticket: OptionTicket(2),
            outcome: OptionOutcome::Taken,
        });
        let taken = ("claude", "model".to_owned(), "large".to_owned());
        assert_eq!(check(&pending(2), &snapshot), (false, vec![taken]));
    }

    #[test]
    fn unit_a_session_that_ended_answers_nothing() {
        let mut snapshot = AgentSnapshot::new(Provider::Claude);
        snapshot.status = AgentStatus::Failed;
        assert_eq!(check(&pending(1), &snapshot), (false, Vec::new()));
    }
}
