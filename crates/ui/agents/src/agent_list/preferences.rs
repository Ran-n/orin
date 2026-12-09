/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 17:15:08.598951
+ Revised: 	2026/12/02 16:35:28.100508
*/

//! Sending a new session the agent's remembered choices (model, effort, mode): one at a time, the
//! model first, because what else an agent offers depends on it. The effort a model allows is only
//! listed once that model is in use.
//!
//! Doesn't own: remembering a choice (`options.rs`).

use crate::shell_data::Workplace;
use orin_agents::{
    AgentSnapshot, AgentStatus, ConfigOption, OptionTicket, options::SHOWN_CATEGORIES,
};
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
    /// A choice the user made for this session before it started, sent before the remembered
    /// value of the same option.
    wanted: Option<Remembered>,
    /// Which mode the session is held in.
    mode: ModeRule,
}

/// Which mode a session is given: the one remembered for its engine, or, in a chat, which has no
/// project to review changes in, the one in which every tool that changes files asks first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ModeRule {
    #[default]
    Remembered,
    AlwaysAsk,
}

impl From<&Workplace> for ModeRule {
    fn from(place: &Workplace) -> Self {
        match place {
            Workplace::Project(_) => Self::Remembered,
            Workplace::Chat(_) => Self::AlwaysAsk,
        }
    }
}

/// One remembered choice to send.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Remembered {
    pub option: String,
    pub value: String,
}

impl Preferences {
    /// A new session's in `place`: a chat's is held in the asking mode.
    pub fn for_place(place: &Workplace) -> Self {
        Self {
            mode: ModeRule::from(place),
            ..Self::default()
        }
    }

    /// A session started for `choice`, which is sent first, keeping the mode rule it already has.
    pub fn wanting(self, choice: Remembered) -> Self {
        Self {
            wanted: Some(choice),
            ..self
        }
    }

    /// Whether `choice` is the one the user made for this session, rather than a remembered one.
    pub fn is_wanted(&self, choice: &Remembered) -> bool {
        self.wanted.as_ref() == Some(choice)
    }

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
        let wanted = Wanted {
            choice: self.wanted.as_ref(),
            mode: self.mode,
        };
        let next = to_send(snapshot, saved, wanted)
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

/// What a session is to be given besides the remembered choices.
#[derive(Clone, Copy)]
struct Wanted<'a> {
    /// The user's own choice for it.
    choice: Option<&'a Remembered>,
    mode: ModeRule,
}

impl Wanted<'_> {
    /// The value `option` is to have: the user's choice of it, the asking mode where the session
    /// is held in it, or what was remembered.
    fn value<'v>(
        &'v self,
        option: &ConfigOption,
        saved: &'v BTreeMap<String, String>,
    ) -> Option<&'v str> {
        let chosen = self.choice.filter(|wanted| wanted.option == option.id);
        if let Some(chosen) = chosen {
            return Some(&chosen.value);
        }
        if self.mode == ModeRule::AlwaysAsk && option.is_mode() {
            return asking(option);
        }
        saved.get(&option.id).map(String::as_str)
    }
}

/// The mode of `option` in which tools that change files ask first; said in the log when the
/// engine offers none Orin knows, since the session then keeps the engine's own.
fn asking(option: &ConfigOption) -> Option<&'static str> {
    let value = option.asking_value();
    if value.is_none() {
        tracing::warn!(target: "orin::agents", option = %option.id, "the engine offers no mode that asks before changing files; the chat keeps its own");
    }
    value
}

/// The wanted and remembered choices the session offers and isn't already using, the model's
/// first.
fn to_send(
    snapshot: &AgentSnapshot,
    saved: &BTreeMap<String, String>,
    wanted: Wanted,
) -> Vec<Remembered> {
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
            let value = wanted.value(option, saved)?;
            (option.current != value && option.offers(value)).then(|| Remembered {
                option: option.id.clone(),
                value: value.to_owned(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests;
