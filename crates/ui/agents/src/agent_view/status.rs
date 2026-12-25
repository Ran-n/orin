/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:39.506261
+ Revised: 	2026/12/25 02:27:38.311518
*/

//! How an agent's status is worded and coloured, and the parts of its conversation opened.

use super::AgentView;
use crate::theme;
use gpui::Context;
use orin_agents::AgentStatus;

/// What the empty message box reads while the agent can take an instruction.
pub const PROMPT_PLACEHOLDER: &str = "Give this agent an intention…";
/// What it reads until the agent can take one: Enter queues the message, which goes out once the
/// agent is ready.
pub const DRAFT_PLACEHOLDER: &str =
    "Write your next message. Enter queues it until the agent is ready.";
/// The same, when Ctrl+Enter (Cmd+Enter on macOS) sends.
const DRAFT_PLACEHOLDER_CTRL: &str = if cfg!(target_os = "macos") {
    "Write your next message. Cmd+Enter queues it until the agent is ready."
} else {
    "Write your next message. Ctrl+Enter queues it until the agent is ready."
};
const SIGN_IN_PLACEHOLDER: &str = "Sign in to send this agent a message.";
const ENDED_PLACEHOLDER: &str = "This session has ended. Start a new agent to go on.";

/// The message box's placeholder for an agent in `status`.
pub fn placeholder(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::Ready => PROMPT_PLACEHOLDER,
        AgentStatus::Starting
        | AgentStatus::Working
        | AgentStatus::WaitingPermission
        | AgentStatus::Cancelling => DRAFT_PLACEHOLDER,
        AgentStatus::AuthRequired => SIGN_IN_PLACEHOLDER,
        AgentStatus::Failed | AgentStatus::Stopped => ENDED_PLACEHOLDER,
    }
}

impl AgentView {
    /// Keep the message box's placeholder in step with the agent's state; while the conversation
    /// moves to another engine, what is written waits as it does while the agent works.
    pub(super) fn sync_placeholder(&mut self, cx: &mut Context<Self>) {
        let placeholder = match self.switching_to() {
            Some(_) => DRAFT_PLACEHOLDER,
            None => placeholder(self.snapshot.status),
        };
        let placeholder = match self.chat.send_key {
            orin_settings::SendKey::CtrlEnter if placeholder == DRAFT_PLACEHOLDER => {
                DRAFT_PLACEHOLDER_CTRL
            }
            _ => placeholder,
        };
        self.composer.update(cx, |editor, cx| {
            if editor.placeholder != placeholder {
                editor.placeholder = placeholder;
                cx.notify();
            }
        });
    }

    /// Open or close the folded part of the conversation named `id`.
    pub fn toggle_open(&mut self, id: &str, cx: &mut Context<Self>) {
        let opened = self.open.insert(id.to_owned());
        if !opened {
            self.open.remove(id);
        }
        tracing::debug!(target: "orin::agents", id, opened, "conversation part toggled");
        if id.starts_with("steps-") {
            self.reshape_rows();
        } else {
            self.remeasure_rows();
        }
        cx.notify();
    }
}

pub fn status_label(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::Starting => "Connecting…",
        AgentStatus::Ready => "Ready",
        AgentStatus::Working => "Working…",
        AgentStatus::WaitingPermission => "Needs your approval",
        AgentStatus::Cancelling => "Cancelling…",
        AgentStatus::AuthRequired => "Sign in required",
        AgentStatus::Failed => "Stopped after an error",
        AgentStatus::Stopped => "Stopped",
    }
}

/// Status colour: green when it can take work, walnut while busy, warning when it needs you.
pub fn status_color(status: AgentStatus) -> u32 {
    match status {
        AgentStatus::Ready => theme::colors().accent,
        AgentStatus::Starting | AgentStatus::Working | AgentStatus::Cancelling => {
            theme::colors().walnut
        }
        AgentStatus::WaitingPermission | AgentStatus::AuthRequired => theme::colors().warning,
        AgentStatus::Failed => theme::colors().error,
        AgentStatus::Stopped => theme::colors().faint,
    }
}
