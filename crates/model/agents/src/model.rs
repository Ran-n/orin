// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 17:35:21.271627
//+ Revised: 	2026/11/24 07:47:19.576363
// -----------------------------------------------------------------------------

//! What a session's conversation is made of: messages, tool calls, the plan, the approvals and
//! sign-ins it waits on, and the snapshot that holds them all.
//!
//! Doesn't own: how any of it changes (`state.rs`, `updates.rs`, `permissions.rs`).

use std::{path::PathBuf, time::SystemTime};

use serde::{Deserialize, Serialize};

use super::{
    Provider,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MessageRole {
    User,
    Agent,
    Thought,
    /// Something Orin says about the session itself, such as that the agent's memory of the
    /// conversation above was lost.
    Notice,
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
}

impl AgentMessage {
    /// A message with no times recorded.
    pub fn new(role: MessageRole, text: impl Into<String>) -> Self {
        Self {
            role,
            text: text.into(),
            started: None,
            finished: None,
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
    pub raw_input: Option<serde_json::Value>,
    pub raw_output: Option<serde_json::Value>,
    /// How many messages the conversation held when this call first appeared: the call is
    /// shown after that many messages, where it happened, rather than below the whole reply.
    pub after_message: usize,
    /// The size of `raw_input` and `raw_output` as JSON, measured when they are set so the
    /// conversation's size can be checked on every streamed chunk without serialising them again.
    #[serde(skip)]
    pub raw_bytes: usize,
    /// `content` holds text the agent meant to be read, so the same text in `raw_output` isn't
    /// kept beside it.
    #[serde(skip)]
    pub content_has_text: bool,
    /// Some of what the agent reported was too long and was cut.
    #[serde(skip)]
    pub shortened: bool,
}

impl ToolCall {
    /// Measure `raw_input` and `raw_output` again after either changed.
    pub(super) fn measure_raw(&mut self) {
        self.raw_bytes = self.raw_input.as_ref().map_or(0, json_len)
            + self.raw_output.as_ref().map_or(0, json_len);
    }
}

/// One step of the plan an agent reports, with the agent's own status for it
/// (`pending`, `in_progress`, or `completed`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanEntry {
    pub content: String,
    pub status: String,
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
    pub messages: Vec<AgentMessage>,
    pub tool_calls: Vec<ToolCall>,
    /// The agent's current plan; each plan update replaces the whole list.
    pub plan: Vec<PlanEntry>,
    pub pending_permissions: Vec<PendingPermission>,
    pub changed_files: Vec<PathBuf>,
    pub error: Option<String>,
    pub stop_reason: Option<String>,
    pub auth_methods: Vec<AuthMethod>,
    /// Session options the agent offers, such as its models.
    pub config_options: Vec<ConfigOption>,
    /// How the latest option changes ended.
    #[serde(default)]
    pub option_results: Vec<OptionResult>,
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
