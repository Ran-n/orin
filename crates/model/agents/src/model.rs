/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 17:35:21.271627
+ Revised: 	2026/12/27 03:43:36.675426
*/

//! What a session's conversation is made of: messages, tool calls, the plan, the approvals and
//! sign-ins it waits on, and the snapshot that holds them all.
//!
//! Doesn't own: how any of it changes (`state.rs`, `updates.rs`, `permissions.rs`).

use std::{path::PathBuf, sync::Arc, time::SystemTime};

use serde::{Deserialize, Serialize};

mod usage;
pub use usage::{ContextUsage, Cost};

use super::{
    Provider,
    attachments::ImageAttachment,
    options::{ConfigOption, OptionResult},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgentStatus {
    Starting,
    Ready,
    Working,
    WaitingPermission,
    Cancelling,
    AuthRequired,
    Failed,
    Stopped,
}

/// A cause of a session's failure that Orin does something about, beyond showing its error.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FailureCause {
    /// The agent can't open the earlier session again.
    NotReopened,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MessageRole {
    User,
    Agent,
    Thought,
    /// Something Orin says about the session itself, such as that the agent's memory of the
    /// conversation above was lost.
    Notice,
    /// The conversation moved to another engine here: "Switched to GPT-5 · ChatGPT", with the
    /// time it did.
    Switch,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentMessage {
    pub role: MessageRole,
    pub text: String,
    /// When its first chunk arrived (for the user's message: when it was sent). Absent in
    /// conversations saved before Orin recorded it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub started: Option<SystemTime>,
    /// When the next update of another kind arrived, or the turn ended: the end of a reasoning
    /// run. Only reasoning records it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finished: Option<SystemTime>,
    /// Images the user sent with the message.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attachments: Vec<ImageAttachment>,
}

impl AgentMessage {
    /// A message with no times recorded.
    pub fn new(role: MessageRole, text: impl Into<String>) -> Self {
        Self {
            role,
            text: text.into(),
            started: None,
            finished: None,
            attachments: Vec::new(),
        }
    }

    /// How long a finished reasoning run took, in whole seconds rounded, at least 1; `None` while
    /// it is still going, for other messages, and when no times were recorded.
    pub fn thought_seconds(&self) -> Option<u64> {
        if self.role != MessageRole::Thought {
            return None;
        }
        let taken = self.finished?.duration_since(self.started?).ok()?;
        Some(((taken.as_millis() + 500) / 1000).max(1) as u64)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub status: String,
    pub content: Vec<String>,
    pub locations: Vec<PathBuf>,
    pub diff_paths: Vec<PathBuf>,
    /// The changes the call made or proposes, file by file, as the agent reported them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub diffs: Vec<ToolDiff>,
    pub raw_input: Option<serde_json::Value>,
    pub raw_output: Option<serde_json::Value>,
    /// How many messages the conversation held when this call first appeared: the call is
    /// shown after that many messages, where it happened, rather than below the whole reply.
    pub after_message: usize,
    /// `content` holds text the agent meant to be read, so the same text in `raw_output` isn't
    /// kept beside it.
    #[serde(skip)]
    pub content_has_text: bool,
    /// Some of what the agent reported was too long and was cut.
    #[serde(skip)]
    pub shortened: bool,
}

/// A file's text before and after a call's change, as ACP's `diff` content carries it; the text
/// before is empty for a new file.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolDiff {
    pub path: String,
    pub old_text: String,
    pub new_text: String,
    /// Orin kept only the start of one of its texts, so the edit can't be reversed.
    #[serde(default)]
    pub shortened: bool,
}

impl ToolDiff {
    /// The bytes it holds, for the call's output budget.
    pub fn len(&self) -> usize {
        self.path.len() + self.old_text.len() + self.new_text.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// One step of the plan an agent reports, with the agent's own status for it
/// (`pending`, `in_progress`, or `completed`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanEntry {
    pub content: String,
    pub status: String,
}

/// A slash command the agent offers (ACP `available_commands_update`), run by sending
/// `/name` and any input as an ordinary message.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AvailableCommand {
    /// The name without its `/`.
    pub name: String,
    pub description: String,
    /// What to type after the name, such as "query"; `None` for a command that takes no input.
    pub hint: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionOption {
    pub option_id: String,
    pub name: String,
    pub kind: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingPermission {
    pub request_id: String,
    pub title: String,
    pub tool_call_id: String,
    pub options: Vec<PermissionOption>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthMethod {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentSnapshot {
    pub provider: Provider,
    pub status: AgentStatus,
    pub session_id: Option<String>,
    /// Shared, so a snapshot copies pointers rather than text, and an unchanged entry compares
    /// equal by address: copying and comparing a long conversation stays cheap.
    pub messages: Vec<Arc<AgentMessage>>,
    pub tool_calls: Vec<Arc<ToolCall>>,
    /// The agent's current plan; each plan update replaces the whole list.
    pub plan: Vec<PlanEntry>,
    pub pending_permissions: Vec<PendingPermission>,
    pub changed_files: Vec<PathBuf>,
    /// The changed files the developer accepted, as reported; a file changed again leaves it.
    #[serde(default)]
    pub reviewed_files: Vec<PathBuf>,
    pub error: Option<String>,
    pub stop_reason: Option<String>,
    pub auth_methods: Vec<AuthMethod>,
    /// Session options the agent offers, such as its models.
    pub config_options: Vec<ConfigOption>,
    /// How the latest option changes ended.
    #[serde(default)]
    pub option_results: Vec<OptionResult>,
    /// The agent said it reads images sent with a message (ACP `promptCapabilities.image`).
    #[serde(default)]
    pub prompt_images: bool,
    /// The agent said it takes files' text embedded in a message (ACP
    /// `promptCapabilities.embeddedContext`), so selected lines go as `resource` blocks.
    #[serde(default)]
    pub prompt_embedded: bool,
    /// The slash commands the agent offers, in its order; each update replaces the whole list.
    #[serde(default)]
    pub commands: Vec<AvailableCommand>,
    /// The model's context window in tokens, from the engine's latest usage report; `None` until
    /// it sends one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_window: Option<u64>,
    /// How full the context is, from the latest well-formed usage report; `None` until one
    /// arrives, and for agents that never send one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<ContextUsage>,
    /// How the agent can open this session again once it is closed.
    #[serde(default)]
    pub reopen: crate::Reopen,
    /// The agent is replaying an earlier conversation (`session/load`), so the user's messages
    /// come from it rather than from what Orin sent.
    #[serde(default)]
    pub replaying: bool,
    /// What made the session fail, where Orin acts on it; `error` says it to the person.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failure_cause: Option<FailureCause>,
    /// The name the user gave the session, shown in place of any other.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The name the agent gave the session (ACP `session_info_update`), shown until the user
    /// names it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_title: Option<String>,
}

/// The length of `value` as compact JSON, measured without building the string.
pub(super) fn json_len(value: &serde_json::Value) -> usize {
    struct Counter(usize);
    impl std::io::Write for Counter {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0 += bytes.len();
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut counter = Counter(0);
    // Writing a `Value` to an infallible writer can't fail.
    if serde_json::to_writer(&mut counter, value).is_err() {
        return value.to_string().len();
    }
    counter.0
}

#[cfg(test)]
mod size_tests {
    use super::json_len;

    #[test]
    fn unit_json_length_matches_the_serialised_text() {
        for value in [
            serde_json::json!(null),
            serde_json::json!({"path": "src/ñ.rs", "lines": [1, 2, 3], "nested": {"ok": true}}),
            serde_json::json!("quote \" and newline \n"),
        ] {
            assert_eq!(json_len(&value), value.to_string().len());
        }
    }
}
