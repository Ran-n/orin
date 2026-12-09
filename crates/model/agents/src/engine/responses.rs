/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:37.774619
+ Revised: 	2026/12/02 16:35:23.700005
*/

//! What the agent's answer to each of Orin's requests does to the session.

use super::*;
use crate::{
    AgentSnapshot, OptionOutcome, limits::id_fits, options, protocol::AUTH_REQUIRED,
    reopen::REOPEN_FAILED, updates,
};

const NO_SESSION_ID: &str = "The agent's adapter didn't open a session Orin can use. Update the adapter, then start a new session.";
/// Shown at the top of a session gone on with by `session/resume`, whose messages the agent keeps.
pub(super) const RESUMED_NOTICE: &str =
    "Continued from an earlier session; its messages aren't shown here";
/// JSON-RPC: the session asked for isn't there.
const NOT_FOUND: i64 = -32002;

/// Why an earlier session couldn't be opened again. The agent's own words are untrusted, so only
/// its error code chooses what is said.
fn reopen_refused(frame: &Value) -> anyhow::Error {
    let reason = if frame["error"]["code"].as_i64() == Some(NOT_FOUND) {
        "the agent no longer has it."
    } else {
        "the agent refused to open it."
    };
    tracing::warn!(target: "orin::agents", "agent refused to reopen an earlier session");
    anyhow::anyhow!("{REOPEN_FAILED}{reason}")
}

/// Shown in a conversation that goes on in a new session, which starts with no memory of it.
const NEW_SESSION_NOTICE: &str =
    "Signed in again. The agent started a new session and doesn't remember the conversation above.";

impl Engine {
    pub(super) fn response(&mut self, request: Request, frame: &Value) -> Result<()> {
        let result = match protocol::response_result(frame) {
            Ok(result) => result,
            Err(error) => return self.refused(request, frame, error),
        };
        match request {
            Request::Initialize => self.initialized(result),
            Request::NewSession => self.session_opened(result),
            Request::LoadSession | Request::ResumeSession => {
                self.reopened(&request, result);
                Ok(())
            }
            Request::Prompt | Request::Handoff => self.turn_ended(result),
            Request::Authenticate => self.open_session(),
            Request::SetConfig(change) => {
                self.option_changed(change, result);
                Ok(())
            }
        }
    }

    /// The agent answered a request with an error. Only an error in starting ends the session.
    fn refused(&mut self, request: Request, frame: &Value, error: anyhow::Error) -> Result<()> {
        let needs_sign_in = frame["error"]["code"].as_i64() == Some(AUTH_REQUIRED);
        match request {
            // A refused choice, whatever the reason, leaves a running turn as it is.
            Request::SetConfig(change) => self.option_refused(&change, &error),
            Request::Prompt | Request::Handoff => {
                self.prompt_refused(&error)?;
                if needs_sign_in {
                    self.sign_in_required(&error);
                }
            }
            Request::Authenticate => self.sign_in_required(&error),
            _ if needs_sign_in => self.sign_in_required(&error),
            Request::LoadSession | Request::ResumeSession => {
                return Err(reopen_refused(frame));
            }
            _ => return Err(error),
        }
        Ok(())
    }

    fn sign_in_required(&mut self, error: &anyhow::Error) {
        let mut state = lock(&self.state);
        state.status = AgentStatus::AuthRequired;
        state.error = Some(error.to_string());
        self.deadline = None;
    }

    /// A refused option change leaves the session usable.
    fn option_refused(&mut self, change: &OptionChange, error: &anyhow::Error) {
        tracing::warn!(target: "orin::agents", "agent refused a session option change");
        let message = error.to_string();
        let mut state = lock(&self.state);
        state.error = Some(message.clone());
        state.record_option(change.ticket, OptionOutcome::Refused);
        self.option_error = Some(message);
    }

    /// A refused message ends that turn only, so the user can try again.
    fn prompt_refused(&mut self, error: &anyhow::Error) -> Result<()> {
        tracing::warn!(target: "orin::agents", "agent refused a message");
        self.cancel_permissions()?;
        let mut state = lock(&self.state);
        state.error = Some(error.to_string());
        state.end_turn();
        state.status = AgentStatus::Ready;
        self.deadline = None;
        Ok(())
    }

    fn session_opened(&mut self, result: &Value) -> Result<()> {
        let id = result["sessionId"]
            .as_str()
            .filter(|id| !id.is_empty() && id_fits(id))
            .context(NO_SESSION_ID)?;
        let mut state = lock(&self.state);
        if state.session_id.is_some() && !state.messages.is_empty() {
            state.notice(NEW_SESSION_NOTICE);
            state.plan.clear();
        }
        state.session_id = Some(id.into());
        state.config_options = options::from_session(result);
        state.status = AgentStatus::Ready;
        state.error = None;
        self.deadline = None;
        Ok(())
    }

    /// The earlier session is open again: ready for a message, and new from here on, so a later
    /// sign-in opens a new session rather than replaying this one.
    fn reopened(&mut self, request: &Request, result: &Value) {
        self.start = Start::New;
        let mut state = lock(&self.state);
        state.replaying = false;
        let offered = options::from_session(result);
        if !offered.is_empty() {
            state.config_options = offered;
        }
        if matches!(request, Request::ResumeSession) {
            state.notice(RESUMED_NOTICE);
        }
        state.status = AgentStatus::Ready;
        state.error = None;
        self.deadline = None;
        tracing::info!(target: "orin::agents", "an earlier agent session is open again");
    }

    fn turn_ended(&mut self, result: &Value) -> Result<()> {
        let stop = result["stopReason"]
            .as_str()
            .context("Agent did not provide a prompt stop reason.")?;
        self.cancel_permissions()?;
        let mut state = lock(&self.state);
        state.stop_reason = Some(stop.into());
        state.end_turn();
        state.status = AgentStatus::Ready;
        self.deadline = None;
        Ok(())
    }

    /// The agent took a choice: show what it now offers, or at least the choice itself.
    fn option_changed(&mut self, change: OptionChange, result: &Value) {
        let mut state = lock(&self.state);
        let updated = options::from_config_options(&result["configOptions"]);
        if !updated.is_empty() {
            updates::replace_options(&mut state, updated);
        } else if let Some(option) = state
            .config_options
            .iter_mut()
            .find(|option| option.id == change.option_id)
        {
            option.current = change.value.clone();
        }
        let outcome = outcome_of(&change, &state);
        state.record_option(change.ticket, outcome);
        // A refused choice's error no longer applies once a choice is taken.
        if let Some(refused) = self.option_error.take()
            && state.error.as_deref() == Some(refused.as_str())
        {
            state.error = None;
        }
        tracing::info!(target: "orin::agents", option = %change.option_id, ?outcome, "agent answered an option change");
    }
}

/// An accepted change counts as taken only if the agent now uses the value asked for.
fn outcome_of(change: &OptionChange, state: &AgentSnapshot) -> OptionOutcome {
    let used = state
        .config_options
        .iter()
        .any(|option| option.id == change.option_id && option.current == change.value);
    if used {
        OptionOutcome::Taken
    } else {
        OptionOutcome::Refused
    }
}
