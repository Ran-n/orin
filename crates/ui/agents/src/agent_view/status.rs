/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:39.506261
+ Revised: 	2026/12/27 04:11:53.406352
*/

//! How an agent's status is worded and coloured, and the parts of its conversation opened.

use super::AgentView;
use crate::{
    texts::{conversation, message_box, sessions},
    theme,
};
use gpui::Context;
use orin_agents::AgentStatus;
use orin_settings::SendKey;

/// What the empty message box reads until the agent can take an instruction: `key` queues the
/// message, which goes out once the agent is ready.
pub(super) fn draft_placeholder(key: SendKey) -> &'static str {
    match key {
        SendKey::Enter => message_box::draft_enter(),
        SendKey::CtrlEnter if cfg!(target_os = "macos") => message_box::draft_cmd_enter(),
        SendKey::CtrlEnter => message_box::draft_ctrl_enter(),
    }
}

/// The message box's placeholder for an agent in `status`, where `key` sends.
pub fn placeholder(status: AgentStatus, key: SendKey) -> &'static str {
    match status {
        AgentStatus::Ready => message_box::intention(),
        AgentStatus::Starting
        | AgentStatus::Working
        | AgentStatus::WaitingPermission
        | AgentStatus::Cancelling => draft_placeholder(key),
        AgentStatus::AuthRequired => message_box::sign_in_to_send(),
        AgentStatus::Failed | AgentStatus::Stopped => conversation::ended(),
    }
}

impl AgentView {
    /// Keep the message box's placeholder in step with the agent's state and the language; while the
    /// conversation moves to another engine, what is written waits as it does while the agent works.
    pub(super) fn sync_placeholder(&mut self, cx: &mut Context<Self>) {
        let placeholder = match self.switching_to() {
            Some(_) => draft_placeholder(self.chat.send_key),
            None => placeholder(self.snapshot.status, self.chat.send_key),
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
        AgentStatus::Starting => sessions::connecting(),
        AgentStatus::Ready => sessions::ready(),
        AgentStatus::Working => sessions::working(),
        AgentStatus::WaitingPermission => sessions::needs_approval(),
        AgentStatus::Cancelling => sessions::cancelling(),
        AgentStatus::AuthRequired => sessions::sign_in_required(),
        AgentStatus::Failed => sessions::stopped_after_error(),
        AgentStatus::Stopped => sessions::stopped(),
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
