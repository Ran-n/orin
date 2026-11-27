// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:38.133681
//+ Revised: 	2026/11/25 19:50:51.961097
// -----------------------------------------------------------------------------

//! The live state of one agent session, shared between its threads, and the limits that
//! keep a conversation bounded.

use super::{AgentMessage, AgentSnapshot, AgentStatus, MessageRole, Provider, tool_status};
use anyhow::{Result, ensure};
use std::{
    sync::{Arc, Mutex, MutexGuard},
    time::SystemTime,
};

pub(super) type SharedState = Arc<Mutex<AgentSnapshot>>;
pub(super) const MAX_MESSAGES: usize = 1_000;
pub(super) const MAX_TEXT_BYTES: usize = 2 * 1_024 * 1_024;
pub(super) const MAX_TOOLS: usize = 1_000;
pub(super) const MAX_PLAN_ENTRIES: usize = 200;

/// The stop reason of a turn the user cancelled, as ACP names it.
const CANCELLED: &str = "cancelled";

/// The conversation is as long as it may get, which is no fault of the agent's.
#[derive(Debug, thiserror::Error)]
#[error("{0}; start a new session.")]
pub(super) struct LimitReached(pub String);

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
            error: None,
            stop_reason: None,
            auth_methods: Vec::new(),
            config_options: Vec::new(),
            option_results: Vec::new(),
        }
    }

    pub fn is_busy(&self) -> bool {
        matches!(
            self.status,
            AgentStatus::Working | AgentStatus::WaitingPermission | AgentStatus::Cancelling
        )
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

    pub(super) fn message(&mut self, role: MessageRole, text: &str) -> Result<()> {
        self.ensure_text_fits(text)?;
        if self.continues(role)
            && let Some(message) = self.messages.last_mut()
        {
            message.text.push_str(text);
            // Reasoning that goes on hasn't ended, whatever came between its chunks.
            message.finished = None;
            return Ok(());
        }
        self.start_message(role, text)
    }

    /// Everything the session shows, and `text`, stays within the conversation's size limit.
    pub(super) fn ensure_text_fits(&self, text: &str) -> Result<()> {
        ensure!(
            self.text_bytes().saturating_add(text.len()) <= MAX_TEXT_BYTES,
            LimitReached(format!(
                "Conversation reached its {} MiB text limit",
                MAX_TEXT_BYTES >> 20
            ))
        );
        Ok(())
    }

    /// Whether the conversation can still take the user's `text`.
    pub(super) fn ensure_room_for_prompt(&self, text: &str) -> Result<()> {
        self.ensure_text_fits(text)?;
        self.ensure_message_fits()
    }

    fn ensure_message_fits(&self) -> Result<()> {
        ensure!(
            self.messages.len() < MAX_MESSAGES,
            LimitReached("Conversation reached its message limit".into())
        );
        Ok(())
    }

    fn start_message(&mut self, role: MessageRole, text: &str) -> Result<()> {
        self.ensure_message_fits()?;
        self.finish_thought();
        self.messages.push(AgentMessage {
            started: Some(SystemTime::now()),
            ..AgentMessage::new(role, text)
        });
        Ok(())
    }

    /// Say something about the session itself in the conversation.
    pub(super) fn notice(&mut self, text: &str) -> Result<()> {
        self.ensure_text_fits(text)?;
        self.start_message(MessageRole::Notice, text)
    }

    /// The turn is over, however it ended: the reasoning ends with it, and a call that got no
    /// result won't get one. A late result still replaces the mark, and so does work that goes on
    /// in the background: ACP doesn't limit updates to turns, except after a cancel (see
    /// [`Self::stop_leftover`]).
    pub(super) fn end_turn(&mut self) {
        self.finish_thought();
        for call in &mut self.tool_calls {
            if tool_status::is_running(&call.status) {
                call.status = tool_status::STOPPED.to_owned();
            }
        }
    }

    /// Mark the call at `index` stopped when it says it runs though its turn was cancelled: ACP
    /// has an agent send everything before it answers a cancel, so nothing runs after that.
    pub(super) fn stop_leftover(&mut self, index: usize) {
        let cancelled = !self.is_busy() && self.stop_reason.as_deref() == Some(CANCELLED);
        let call = &mut self.tool_calls[index];
        if cancelled && tool_status::is_running(&call.status) {
            call.status = tool_status::STOPPED.to_owned();
        }
    }

    /// Something other than reasoning happened, or the turn ended: the last reasoning run, if
    /// still open, ends now.
    pub(super) fn finish_thought(&mut self) {
        if let Some(message) = self.messages.last_mut()
            && message.role == MessageRole::Thought
            && message.finished.is_none()
        {
            message.finished = Some(SystemTime::now());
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

    pub(super) fn text_bytes(&self) -> usize {
        let messages: usize = self.messages.iter().map(|message| message.text.len()).sum();
        let tools: usize = self
            .tool_calls
            .iter()
            .map(|tool| {
                let content = tool.content.iter().map(String::len).sum::<usize>();
                tool.title.len() + content + tool.raw_bytes
            })
            .sum();
        let plan: usize = self.plan.iter().map(|entry| entry.content.len()).sum();
        messages + tools + plan
    }
}

pub(super) fn lock(state: &SharedState) -> MutexGuard<'_, AgentSnapshot> {
    state.lock().unwrap_or_else(|poisoned| {
        tracing::error!("agent state lock was poisoned");
        // Recovered once: the next lock finds the failed session instead of failing it again.
        state.clear_poison();
        let mut state = poisoned.into_inner();
        state.fail("Agent state was interrupted. Start a new session.".into());
        state
    })
}
