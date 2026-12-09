/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.898852
+ Revised: 	2026/12/02 16:35:20.898852
*/

//! The message box's keys as Settings › Agents choose them: Enter or Ctrl+Enter sends (the hint,
//! Send's tooltip and the box follow), and Escape stops the agent while it works, or declines the
//! request it waits on. Menus take Escape first (`command_menu.rs`).

use super::AgentView;
use gpui::{App, Context};
use orin_agents::AgentStatus;
use orin_settings::{AgentChat, EscapeKey, SendKey};
use std::rc::Rc;

/// Reads Settings › Agents when a key needs it.
pub type ChatSetting = Rc<dyn Fn(&App) -> AgentChat>;

/// The defaults, for views made without the settings (tests, chats' first frame).
pub fn default_chat() -> ChatSetting {
    Rc::new(|_| AgentChat::default())
}

/// The hint under the box while the agent is ready.
pub fn send_hint(key: SendKey) -> &'static str {
    match key {
        SendKey::Enter => "Enter to send · Shift+Enter for a new line",
        SendKey::CtrlEnter if cfg!(target_os = "macos") => {
            "Cmd+Enter to send · Enter for a new line"
        }
        SendKey::CtrlEnter => "Ctrl+Enter to send · Enter for a new line",
    }
}

/// The key that sends, as Send's tooltip names it.
pub fn send_key_label(key: SendKey) -> &'static str {
    match key {
        SendKey::Enter => "Enter",
        SendKey::CtrlEnter if cfg!(target_os = "macos") => "Cmd+Enter",
        SendKey::CtrlEnter => "Ctrl+Enter",
    }
}

impl AgentView {
    /// Take in Settings › Agents as they are now: the message box gets the send key chosen.
    pub(super) fn sync_chat(&mut self, cx: &mut Context<Self>) {
        let chat = (self.chat_from)(cx);
        if self.chat == chat {
            return;
        }
        let key = chat.send_key;
        let reshape = self.chat.conversation_view != chat.conversation_view
            || self.chat.message_times != chat.message_times;
        self.chat = chat;
        if reshape {
            self.reshape_rows();
        }
        self.composer.update(cx, |editor, _| editor.send_key = key);
        self.sync_placeholder(cx);
        cx.notify();
    }

    /// Escape in the message box with no menu open: with Settings › Agents' choice on, it stops
    /// a working agent, or declines the oldest request it waits on; `false` when it did nothing.
    pub(crate) fn escape_pressed(&mut self, cx: &mut Context<Self>) -> bool {
        if (self.chat_from)(cx).escape != EscapeKey::Stops {
            return false;
        }
        match self.snapshot.status {
            AgentStatus::WaitingPermission => {
                let Some(oldest) = self.snapshot.pending_permissions.first() else {
                    return false;
                };
                let request = oldest.request_id.clone();
                tracing::info!(target: "orin::agents", request, "Escape declined the request");
                self.permission(&request, None, cx);
                true
            }
            AgentStatus::Working => {
                tracing::info!(target: "orin::agents", "Escape stopped the agent");
                self.cancel(cx);
                true
            }
            _ => false,
        }
    }
}
