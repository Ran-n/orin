// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:57:24.814370
//+ Revised: 	2026/11/23 16:57:24.814370
// -----------------------------------------------------------------------------

//! How each option change ended, so whoever asked for one learns its own outcome: every refusal
//! reads the same, so the session's error can't tell one change from another.

use crate::AgentSnapshot;
use serde::{Deserialize, Serialize};

/// How many outcomes a session keeps; the oldest goes first.
const MAX_RESULTS: usize = 32;

/// Which change an outcome belongs to: [`crate::AgentSession::set_config_option`] hands it out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct OptionTicket(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum OptionOutcome {
    /// The agent now uses the value that was asked for.
    Taken,
    /// The agent refused it, or answered with another value.
    Refused,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OptionResult {
    pub ticket: OptionTicket,
    pub outcome: OptionOutcome,
}

impl AgentSnapshot {
    /// How the change with `ticket` ended; `None` while the agent hasn't answered.
    pub fn option_outcome(&self, ticket: OptionTicket) -> Option<OptionOutcome> {
        self.option_results
            .iter()
            .find(|result| result.ticket == ticket)
            .map(|result| result.outcome)
    }

    pub(crate) fn record_option(&mut self, ticket: OptionTicket, outcome: OptionOutcome) {
        if self.option_results.len() == MAX_RESULTS {
            self.option_results.remove(0);
        }
        self.option_results.push(OptionResult { ticket, outcome });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Provider;

    #[test]
    fn unit_each_change_has_its_own_outcome_and_only_the_newest_are_kept() {
        let mut state = AgentSnapshot::new(Provider::Claude);
        for ticket in 0..MAX_RESULTS as u64 {
            state.record_option(OptionTicket(ticket), OptionOutcome::Refused);
        }
        let last = OptionTicket(MAX_RESULTS as u64);
        assert_eq!(state.option_outcome(last), None, "not answered yet");
        state.record_option(last, OptionOutcome::Taken);
        assert_eq!(state.option_outcome(last), Some(OptionOutcome::Taken));
        assert_eq!(state.option_outcome(OptionTicket(0)), None, "forgotten");
        assert_eq!(state.option_results.len(), MAX_RESULTS);
    }
}
