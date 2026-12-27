/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 03:18:51.971702
+ Revised: 	2026/12/27 03:43:36.448602
*/

//! Moving a conversation to another engine: the new engine's session, once started, is given the
//! chosen model, then the conversation so far as a handoff whose reply nobody sees; only then does
//! it take the old session's place. Until then the old session goes on as it was, and if any step
//! fails the new one is ended and the reason given.
//!
//! The caller steps it from its own loop (the window's poll), so nothing here blocks or waits, and
//! the new session is always somewhere quitting can end it ([`EngineSwitch::session`]).
//!
//! Doesn't own: the handoff's text (`handoff.rs`) or how the conversations join (`carry.rs`).

#[cfg(test)]
mod step_tests;
#[cfg(test)]
mod tests;

use crate::{
    AgentSession, AgentSnapshot, AgentStatus, OptionOutcome, OptionTicket, Words, full_sentence,
    handoff, texts::engines as texts,
};
use anyhow::{Result, bail};
use std::{
    sync::{Arc, Mutex, MutexGuard},
    time::{Duration, Instant},
};

/// The longest a switch may take, from the new engine's start to the end of its handoff turn: a
/// first start through npx downloads the adapter, and a long conversation takes a while to read.
pub const SWITCH_LIMIT: Duration = Duration::from_secs(300);

/// The model the new engine is to use: its model option and the value chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelPick {
    pub option: String,
    pub value: String,
}

/// How a switch stands after a step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SwitchStep {
    Waiting,
    /// The new session has the model and the conversation: it can take the old one's place.
    Ready,
    /// It can't go on, for the reason given in the language in use; the new session is to be ended.
    Failed(String),
}

/// Where the new session is in being made ready.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Starting,
    Choosing(OptionTicket),
    HandingOff,
    Ready,
}

/// One conversation on its way to another engine.
pub struct EngineSwitch {
    session: Arc<Mutex<AgentSession>>,
    model: ModelPick,
    /// The conversation the handoff is written from.
    conversation: AgentSnapshot,
    stage: Stage,
    deadline: Instant,
}

impl EngineSwitch {
    /// Begin moving `conversation` to `session`, just started on the other engine, with `model`.
    pub fn new(session: AgentSession, model: ModelPick, conversation: AgentSnapshot) -> Self {
        Self {
            session: Arc::new(Mutex::new(session)),
            model,
            conversation,
            stage: Stage::Starting,
            deadline: Instant::now() + SWITCH_LIMIT,
        }
    }

    /// The new engine's session, for quitting or closing to end.
    pub fn session(&self) -> Arc<Mutex<AgentSession>> {
        self.session.clone()
    }

    /// The model the conversation moves to.
    pub fn model(&self) -> &ModelPick {
        &self.model
    }

    /// Take the next step the new session allows, and say how the switch stands.
    pub fn step(&mut self) -> SwitchStep {
        let snapshot = self.lock().snapshot();
        let next = ended(&snapshot)
            .map_or_else(|| self.advance(&snapshot), Err)
            .and_then(|stage| self.in_time(stage));
        match next {
            Ok(Stage::Ready) => SwitchStep::Ready,
            Ok(stage) => {
                self.stage = stage;
                SwitchStep::Waiting
            }
            Err(error) => SwitchStep::Failed(full_sentence(&error)),
        }
    }

    /// The new session, holding `earlier`'s conversation: call once [`Self::step`] says
    /// [`SwitchStep::Ready`]. `earlier` can then be stopped; its images are the new session's now.
    pub fn finish(self, earlier: &Mutex<AgentSession>) -> Arc<Mutex<AgentSession>> {
        let mut earlier = earlier.lock().unwrap_or_else(|poison| poison.into_inner());
        self.lock().take_conversation(&mut earlier);
        self.session
    }

    fn advance(&self, snapshot: &AgentSnapshot) -> Result<Stage> {
        match self.stage {
            Stage::Starting if snapshot.status == AgentStatus::Ready => self.choose(snapshot),
            Stage::Choosing(ticket) => self.chosen(snapshot, ticket),
            Stage::HandingOff if snapshot.status == AgentStatus::Ready => handed_off(snapshot),
            stage => Ok(stage),
        }
    }

    /// Ask for the model; one already in use goes straight to the handoff.
    fn choose(&self, snapshot: &AgentSnapshot) -> Result<Stage> {
        let in_use = snapshot
            .config_options
            .iter()
            .any(|option| option.id == self.model.option && option.current == self.model.value);
        if in_use {
            return self.hand_off(snapshot);
        }
        let ticket = self
            .lock()
            .set_config_option(&self.model.option, &self.model.value)?;
        Ok(Stage::Choosing(ticket))
    }

    fn chosen(&self, snapshot: &AgentSnapshot, ticket: OptionTicket) -> Result<Stage> {
        match snapshot.option_outcome(ticket) {
            Some(OptionOutcome::Taken) => self.hand_off(snapshot),
            Some(OptionOutcome::Refused) => {
                bail!(with_reason(
                    snapshot,
                    |engine, reason| texts::model_refused(engine, reason)
                ))
            }
            None => Ok(Stage::Choosing(ticket)),
        }
    }

    /// Send the conversation, within the share of the new model's window it may take.
    fn hand_off(&self, snapshot: &AgentSnapshot) -> Result<Stage> {
        let budget = handoff::budget(snapshot.context_window);
        let text = handoff::handoff_text(&self.conversation, budget);
        self.lock().hand_off(&text)?;
        tracing::info!(target: "orin::agents", engine = snapshot.provider.label(), chars = text.len(), "conversation handed to another engine");
        Ok(Stage::HandingOff)
    }

    /// `stage`, unless the switch has run out of time before getting there.
    fn in_time(&self, stage: Stage) -> Result<Stage> {
        if stage != Stage::Ready && Instant::now() >= self.deadline {
            bail!(Words::new(|| texts::switch_late(SWITCH_LIMIT.as_secs())));
        }
        Ok(stage)
    }

    fn lock(&self) -> MutexGuard<'_, AgentSession> {
        self.session
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
    }
}

/// The handoff's turn ended: well, or with the engine's refusal.
fn handed_off(snapshot: &AgentSnapshot) -> Result<Stage> {
    if snapshot.error.is_none() {
        return Ok(Stage::Ready);
    }
    bail!(with_reason(snapshot, |engine, reason| {
        texts::conversation_refused(engine, reason)
    }))
}

/// Why the new session can't go on; `None` while it can.
fn ended(snapshot: &AgentSnapshot) -> Option<anyhow::Error> {
    let label = snapshot.provider.label();
    let words = match snapshot.status {
        AgentStatus::Failed => with_reason(snapshot, |engine, reason| {
            texts::not_started(engine, reason)
        }),
        AgentStatus::AuthRequired => Words::new(move || texts::sign_in_first(label)),
        AgentStatus::Stopped => Words::new(move || texts::stopped_early(label)),
        _ => return None,
    };
    Some(words.into())
}

/// What `say` makes of the session's engine and of its error, or that it gave none.
pub(crate) fn with_reason(
    snapshot: &AgentSnapshot,
    say: impl Fn(&str, &str) -> String + Send + Sync + 'static,
) -> Words {
    let (engine, error) = (snapshot.provider.label(), snapshot.error.clone());
    Words::new(move || say(engine, error.as_deref().unwrap_or(texts::no_reason())))
}
