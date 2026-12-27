/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 12:53:02.841271
+ Revised: 	2026/12/27 03:43:37.129673
*/

//! The session's requests to the engine: each checks the state it needs, then queues one control.

use super::*;
use crate::{AttachError, OptionTicket, Prompt, attachments, texts::requests as texts};

impl AgentSession {
    pub fn prompt(&self, text: &str) -> Result<()> {
        self.send(Prompt::text(text))
    }

    /// Send a message with its images and links; refused when it has images and the agent didn't
    /// say it reads them.
    pub fn send(&self, prompt: Prompt) -> Result<()> {
        let Prompt { text, images, .. } = &prompt;
        ensure!(
            !text.trim().is_empty() || !images.is_empty(),
            Words::new(texts::empty_message)
        );
        ensure!(
            text.len() <= MAX_PROMPT_BYTES,
            Words::new(texts::message_too_long)
        );
        let mut state = lock(&self.state);
        ensure!(
            state.status == AgentStatus::Ready,
            Words::new(texts::not_ready_for_message)
        );
        if !images.is_empty() && !state.prompt_images {
            bail!(AttachError::NotTaken(state.provider.label().to_owned()));
        }
        ensure_selection_taken(&state, &prompt)?;
        attachments::ensure_message_fits(images)?;
        self.enqueue(Control::Prompt(prompt))?;
        state.status = AgentStatus::Working;
        state.error = None;
        Ok(())
    }

    /// Give the session `text`, the conversation another engine held, as context only: neither it
    /// nor the reply joins the conversation. A tool the engine asks for meanwhile is refused.
    pub fn hand_off(&self, text: &str) -> Result<()> {
        let mut state = lock(&self.state);
        ensure!(
            state.status == AgentStatus::Ready,
            Words::new(texts::not_ready_for_conversation)
        );
        self.enqueue(Control::Handoff(text.to_owned()))?;
        state.status = AgentStatus::Working;
        state.error = None;
        Ok(())
    }

    pub fn cancel(&self) -> Result<()> {
        let mut state = lock(&self.state);
        ensure!(state.is_busy(), Words::new(texts::nothing_to_cancel));
        ensure!(
            state.status != AgentStatus::Cancelling,
            Words::new(texts::already_cancelling)
        );
        self.enqueue(Control::Cancel)?;
        state.status = AgentStatus::Cancelling;
        Ok(())
    }

    pub fn respond_permission(&self, request_id: &str, option_id: Option<&str>) -> Result<()> {
        let state = lock(&self.state);
        let permission = state
            .pending_permissions
            .iter()
            .find(|request| request.request_id == request_id)
            .context(Words::new(texts::permission_gone))?;
        if let Some(option) = option_id {
            crate::permissions::ensure_offered(permission, option)?;
        }
        self.enqueue(Control::Permission(
            request_id.into(),
            option_id.map(String::from),
        ))
    }

    /// Change a session option, such as the model, to one of the values the agent offers. The
    /// ticket finds how it ended in [`AgentSnapshot::option_outcome`].
    pub fn set_config_option(&self, option_id: &str, value: &str) -> Result<OptionTicket> {
        let state = lock(&self.state);
        ensure!(state.session_id.is_some(), Words::new(texts::not_ready_yet));
        let option = state
            .config_options
            .iter()
            .find(|option| option.id == option_id)
            .context(Words::new(texts::option_not_offered))?;
        ensure!(option.offers(value), Words::new(texts::choice_not_offered));
        let ticket = OptionTicket(self.next_option.fetch_add(1, Ordering::Relaxed));
        self.enqueue(Control::SetConfig(OptionChange {
            ticket,
            option_id: option_id.into(),
            value: value.into(),
        }))?;
        Ok(ticket)
    }

    pub fn authenticate(&self, method_id: &str) -> Result<()> {
        let mut state = lock(&self.state);
        ensure!(
            state.status == AgentStatus::AuthRequired,
            Words::new(texts::not_waiting_for_sign_in)
        );
        ensure!(
            state
                .auth_methods
                .iter()
                .any(|method| method.id == method_id),
            Words::new(texts::method_not_offered)
        );
        self.enqueue(Control::Authenticate(method_id.into()))?;
        state.status = AgentStatus::Starting;
        // The request to sign in is being answered, so it no longer applies.
        state.error = None;
        Ok(())
    }

    fn enqueue(&self, control: Control) -> Result<()> {
        ensure!(
            !self.shutdown.load(Ordering::Acquire),
            Words::new(texts::stopped)
        );
        match self.events.try_send(Event::Control(control)) {
            Ok(()) => Ok(()),
            Err(TrySendError::Full(_)) => bail!(Words::new(texts::busy)),
            Err(TrySendError::Disconnected(_)) => bail!(Words::new(texts::ended)),
        }
    }
}

/// Selected lines go embedded only to an agent that said it takes embedded context, and each
/// fits the selection limit, embedded or quoted; anything else is refused, never dropped.
fn ensure_selection_taken(state: &AgentSnapshot, prompt: &Prompt) -> Result<()> {
    if !prompt.embedded.is_empty() && !state.prompt_embedded {
        let engine = state.provider.label();
        bail!(Words::new(move || texts::selection_not_taken(engine)));
    }
    let longest_embedded = prompt.embedded.iter().map(|block| block.text.len());
    // A quoted selection adds its heading and fences to the text.
    let longest_quoted = prompt
        .quoted
        .iter()
        .map(|text| text.len().saturating_sub(QUOTE_OVERHEAD));
    ensure!(
        longest_embedded
            .chain(longest_quoted)
            .all(|length| length <= crate::mentions::MAX_SELECTION_BYTES),
        Words::new(texts::selection_too_long)
    );
    Ok(())
}

/// Room for a quoted selection's heading and fences beside its text.
const QUOTE_OVERHEAD: usize = 1_024;
