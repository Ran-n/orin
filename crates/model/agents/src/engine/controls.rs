/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 17:52:05.262767
+ Revised: 	2026/12/02 16:35:23.632286
*/

//! What the engine does with each request from the user: send it, or say why it can't be sent.

use super::*;
use crate::{options, permissions};
use serde_json::json;

const NOT_READY: &str = "Agent session is not ready.";

impl Engine {
    pub(super) fn control(&mut self, control: Control) -> Result<()> {
        match control {
            Control::Prompt(prompt) => self.prompt(&prompt),
            Control::Handoff(text) => self.hand_off(text),
            Control::Cancel => self.cancel(),
            Control::Permission(id, option) => self.answer_permission(&id, option.as_deref()),
            Control::SetConfig(change) => self.set_config(change),
            Control::Authenticate(method) => self.authenticate(&method),
        }
    }

    /// Answer a pending request. One already answered, by an earlier press queued with this one,
    /// has nothing left to say: the first answer went.
    fn answer_permission(&mut self, id: &str, option: Option<&str>) -> Result<()> {
        let frame = {
            let mut state = lock(&self.state);
            if !permissions::is_pending(&state, id) {
                tracing::debug!(target: "orin::agents", "a permission answered twice; the first answer went");
                return Ok(());
            }
            permissions::answer(&mut state, id, option)?
        };
        self.send(frame)
    }

    fn session_id(&self) -> Result<String> {
        lock(&self.state).session_id.clone().context(NOT_READY)
    }

    fn prompt(&mut self, prompt: &crate::Prompt) -> Result<()> {
        ensure!(
            !self.prompt_pending(),
            "The agent is already handling a message."
        );
        let session = self.session_id()?;
        // The conversation's copies of the images go to files, outside the lock the window polls;
        // the prompt's own copies are sent, then let go.
        let mut images = prompt.images.clone();
        self.images.keep(&mut images);
        lock(&self.state).user_message(&prompt.text, images);
        let id = self.allocate(Request::Prompt);
        self.send(protocol::prompt(id, &session, prompt))
    }

    /// Send the handoff as a turn of its own, recorded nowhere: its reply is kept out too.
    fn hand_off(&mut self, text: String) -> Result<()> {
        ensure!(
            !self.prompt_pending(),
            "The agent is already handling a message."
        );
        let session = self.session_id()?;
        let id = self.allocate(Request::Handoff);
        self.send(protocol::prompt(id, &session, &crate::Prompt::text(text)))
    }

    fn cancel(&mut self) -> Result<()> {
        self.cancel_permissions()?;
        // The turn already ended (its response raced the cancel): nothing to wait for.
        if !self.prompt_pending() {
            let mut state = lock(&self.state);
            if state.status == AgentStatus::Cancelling {
                state.status = AgentStatus::Ready;
            }
            return Ok(());
        }
        let session = self.session_id()?;
        // `session/cancel` is a notification: only the prompt's response ends the wait.
        self.deadline = Some(Instant::now() + CANCEL_GRACE);
        let cancel = json!({"sessionId": session});
        self.send(protocol::notification("session/cancel", cancel))
    }

    fn set_config(&mut self, change: OptionChange) -> Result<()> {
        let session = self.session_id()?;
        let option = lock(&self.state)
            .config_options
            .iter()
            .find(|option| option.id == change.option_id)
            .cloned()
            .context("The agent no longer offers this option.")?;
        ensure!(
            option.offers(&change.value),
            "The agent does not offer this choice."
        );
        let id = self.allocate(Request::SetConfig(change.clone()));
        let request = options::set_request(id, &session, &option, &change.value);
        self.send(request)
    }

    fn authenticate(&mut self, method: &str) -> Result<()> {
        let id = self.allocate(Request::Authenticate);
        self.deadline = Some(Instant::now() + AUTHENTICATE_TIMEOUT);
        let choice = json!({"methodId": method});
        self.send(protocol::request(id, "authenticate", choice))
    }

    /// Whether a `session/prompt` is waiting for its response.
    fn prompt_pending(&self) -> bool {
        self.pending
            .values()
            .any(|request| matches!(request, Request::Prompt | Request::Handoff))
    }

    /// Whether the turn running is a handoff's, which the conversation doesn't show.
    pub(super) fn handing_off(&self) -> bool {
        self.pending
            .values()
            .any(|request| matches!(request, Request::Handoff))
    }
}
