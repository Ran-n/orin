/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:38.133681
+ Revised: 	2026/12/27 03:43:37.294638
*/

//! The live state of one agent session, shared between its threads.
//!
//! A conversation has no length limit. Messages and tool calls are shared (`Arc`), so the
//! snapshot a view takes copies pointers, not text, and a change copies only the entry it
//! changes; each entry stays small because tool output is cut as it arrives (`limits.rs`), and a
//! sent image's bytes wait in a file rather than here (`image_store.rs`).

use super::{
    AgentMessage, AgentSnapshot, AgentStatus, ConfigOption, FailureCause, ImageAttachment,
    MessageRole, Provider, texts::adapter, tool_status,
};
use std::{
    sync::{Arc, Mutex, MutexGuard},
    time::SystemTime,
};

pub(super) type SharedState = Arc<Mutex<AgentSnapshot>>;
pub(super) const MAX_PLAN_ENTRIES: usize = 200;
/// The most slash commands kept of what an agent offers.
pub(super) const MAX_COMMANDS: usize = 200;

/// The stop reason of a turn the user cancelled, as ACP names it.
const CANCELLED: &str = "cancelled";

impl AgentSnapshot {
    pub fn new(provider: Provider) -> Self {
        Self {
            provider,
            status: AgentStatus::Starting,
            session_id: None,
            messages: Vec::new(),
            tool_calls: Vec::new(),
            plan: Vec::new(),
            pending_permissions: Vec::new(),
            changed_files: Vec::new(),
            reviewed_files: Vec::new(),
            error: None,
            stop_reason: None,
            auth_methods: Vec::new(),
            config_options: Vec::new(),
            option_results: Vec::new(),
            prompt_images: false,
            prompt_embedded: false,
            commands: Vec::new(),
            context_window: None,
            usage: None,
            reopen: crate::Reopen::None,
            replaying: false,
            failure_cause: None,
            title: None,
            agent_title: None,
        }
    }

    pub fn is_busy(&self) -> bool {
        matches!(
            self.status,
            AgentStatus::Working | AgentStatus::WaitingPermission | AgentStatus::Cancelling
        )
    }

    /// The session failed because its agent can't open it again.
    pub fn reopen_failed(&self) -> bool {
        self.status == AgentStatus::Failed && self.failure_cause == Some(FailureCause::NotReopened)
    }

    /// The option that chooses the session's model, when the agent offers one.
    pub fn model_option(&self) -> Option<&ConfigOption> {
        self.config_options.iter().find(|option| option.is_model())
    }

    /// The user has sent the session a message, so it holds a conversation.
    pub fn has_spoken(&self) -> bool {
        self.messages
            .iter()
            .any(|message| message.role == MessageRole::User)
    }

    /// The session is open and between turns, so its options can change.
    pub fn takes_options(&self) -> bool {
        self.status == AgentStatus::Ready
    }

    pub(super) fn fail(&mut self, error: String) {
        self.status = AgentStatus::Failed;
        self.end_turn();
        self.error = Some(error);
        self.pending_permissions.clear();
    }

    pub(super) fn message(&mut self, role: MessageRole, text: &str) {
        if self.continues(role)
            && let Some(message) = self.messages.last_mut()
        {
            let message = Arc::make_mut(message);
            message.text.push_str(text);
            // Reasoning that goes on hasn't ended, whatever came between its chunks.
            message.finished = None;
            return;
        }
        self.start_message(role, text);
    }

    fn start_message(&mut self, role: MessageRole, text: &str) {
        self.finish_thought();
        self.messages.push(Arc::new(AgentMessage {
            started: Some(SystemTime::now()),
            ..AgentMessage::new(role, text)
        }));
    }

    /// The user's message, with the images sent with it (their bytes already moved to files, see
    /// `image_store.rs`). It always starts a message of its own: two messages the user sent are
    /// never run together.
    pub(super) fn user_message(&mut self, text: &str, images: Vec<ImageAttachment>) {
        self.start_message(MessageRole::User, text);
        if let Some(message) = self.messages.last_mut() {
            // Just made, so no snapshot shares it yet: nothing is copied.
            Arc::make_mut(message).attachments = images;
        }
    }

    /// Say something about the session itself in the conversation.
    pub(super) fn notice(&mut self, text: &str) {
        self.start_message(MessageRole::Notice, text);
    }

    /// The turn is over, however it ended: the reasoning ends with it, and a call that got no
    /// result won't get one. A late result still replaces the mark, and so does work that goes on
    /// in the background: ACP doesn't limit updates to turns, except after a cancel (see
    /// [`Self::stop_leftover`]).
    pub(super) fn end_turn(&mut self) {
        self.finish_thought();
        // Only the calls that change are copied: the others stay shared with older snapshots.
        for call in &mut self.tool_calls {
            if tool_status::is_running(&call.status) {
                Arc::make_mut(call).status = tool_status::STOPPED.to_owned();
            }
        }
    }

    /// Mark the call at `index` stopped when it says it runs though its turn was cancelled: ACP
    /// has an agent send everything before it answers a cancel, so nothing runs after that.
    pub(super) fn stop_leftover(&mut self, index: usize) {
        let cancelled = !self.is_busy() && self.stop_reason.as_deref() == Some(CANCELLED);
        let call = &mut self.tool_calls[index];
        if cancelled && tool_status::is_running(&call.status) {
            Arc::make_mut(call).status = tool_status::STOPPED.to_owned();
        }
    }

    /// Something other than reasoning happened, or the turn ended: the last reasoning run, if
    /// still open, ends now.
    pub(super) fn finish_thought(&mut self) {
        if let Some(message) = self.messages.last_mut()
            && message.role == MessageRole::Thought
            && message.finished.is_none()
        {
            Arc::make_mut(message).finished = Some(SystemTime::now());
        }
    }

    /// Whether more text from `role` belongs to the last message rather than a new one.
    fn continues(&self, role: MessageRole) -> bool {
        // A tool call made after the last message ends that message: text that follows the
        // call is a new message, so the conversation reads in the order things happened.
        let interrupted = self
            .tool_calls
            .last()
            .is_some_and(|tool| tool.after_message == self.messages.len());
        let same_speaker = self
            .messages
            .last()
            .is_some_and(|message| message.role == role);
        same_speaker && role != MessageRole::User && !interrupted
    }
}

pub(super) fn lock(state: &SharedState) -> MutexGuard<'_, AgentSnapshot> {
    state.lock().unwrap_or_else(|poisoned| {
        tracing::error!("agent state lock was poisoned");
        // Recovered once: the next lock finds the failed session instead of failing it again.
        state.clear_poison();
        let mut state = poisoned.into_inner();
        state.fail(adapter::state_interrupted().into());
        state
    })
}
