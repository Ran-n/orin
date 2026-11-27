// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:15:08.598951
//+ Revised: 	2026/11/23 17:15:08.598951
// -----------------------------------------------------------------------------

//! Sending a new session the agent's remembered choices (model, effort, mode): one at a time, the
//! model first, because what else an agent offers depends on it. The effort a model allows is only
//! listed once that model is in use.
//!
//! Doesn't own: remembering a choice (`options.rs`).

use orin_agents::{AgentSnapshot, AgentStatus, OptionTicket, options::SHOWN_CATEGORIES};
use std::collections::BTreeMap;

/// Where a new session is in being sent its remembered choices.
#[derive(Debug, Default)]
pub struct Preferences {
    /// The options already sent, each once: a refused choice isn't sent again.
    tried: Vec<String>,
    /// The change the agent hasn't answered yet.
    waiting: Option<OptionTicket>,
    /// Nothing more is sent: an agent that changes its own mode later keeps it.
    done: bool,
}

/// One remembered choice to send.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Remembered {
    pub option: String,
    pub value: String,
}

impl Preferences {
    /// The next remembered choice to send, when the session can take one now.
    pub fn next(
        &mut self,
        snapshot: &AgentSnapshot,
        saved: &BTreeMap<String, String>,
    ) -> Option<Remembered> {
        if self.done || self.is_waiting(snapshot) {
            return None;
        }
        if snapshot.status != AgentStatus::Ready || snapshot.config_options.is_empty() {
            // The user's first message ends the session's start.
            self.done = snapshot.is_busy();
            return None;
        }
        let next = wanted(snapshot, saved)
            .into_iter()
            .find(|choice| !self.tried.contains(&choice.option));
        match &next {
            Some(choice) => self.tried.push(choice.option.clone()),
            None => self.done = true,
        }
        next
    }

    /// The choice was sent as the change `ticket`; the next one waits for its answer.
    pub fn sent(&mut self, ticket: OptionTicket) {
        self.waiting = Some(ticket);
    }

    /// The last choice sent has no answer yet.
    fn is_waiting(&mut self, snapshot: &AgentSnapshot) -> bool {
        if self
            .waiting
            .is_some_and(|ticket| snapshot.option_outcome(ticket).is_some())
        {
            self.waiting = None;
        }
        self.waiting.is_some()
    }
}

/// The remembered choices the session offers and isn't already using, the model's first.
fn wanted(snapshot: &AgentSnapshot, saved: &BTreeMap<String, String>) -> Vec<Remembered> {
    let mut options: Vec<_> = snapshot.config_options.iter().collect();
    options.sort_by_key(|option| {
        SHOWN_CATEGORIES
            .iter()
            .position(|category| option.category.as_deref() == Some(category))
            .unwrap_or(SHOWN_CATEGORIES.len())
    });
    options
        .into_iter()
        .filter_map(|option| {
            let value = saved.get(&option.id)?;
            (option.current != *value && option.offers(value)).then(|| Remembered {
                option: option.id.clone(),
                value: value.clone(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests;
