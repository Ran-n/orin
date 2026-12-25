/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 05:58:37.645932
+ Revised: 	2026/12/24 13:44:44.072488
*/

//! A chat's own window: opening one with New chat, reading what the driver reports of it, and
//! clicking and typing in it with posted messages, as `window.rs` does for the main window.

use crate::rendered::{
    driver::{AppDriver, center_of},
    window::AppWindow,
};
use anyhow::{Context, Result};
use serde_json::Value;
use std::{thread, time::Duration};

/// The title a chat window opens with.
pub const FIRST_TITLE: &str = "Orin — Chat";

/// One chat window, known by its chat's folder, which stays as its title changes.
pub struct ChatWindow {
    pub window: AppWindow,
    pub folder: String,
}

/// The chat windows the driver reports.
pub fn chat_windows(state: &Value) -> &[Value] {
    state["chat_windows"].as_array().map_or(&[], Vec::as_slice)
}

/// The session of the chat `chat` reports, from the agent list's sessions.
pub fn chat_session<'a>(state: &'a Value, chat: &Value) -> Option<&'a Value> {
    let index = chat["session"].as_u64()?;
    state["agent_sessions"].get(usize::try_from(index).ok()?)
}

/// Whether the chat `chat` reports is ready for a message.
fn ready(state: &Value, chat: &Value) -> bool {
    chat_session(state, chat).is_some_and(|session| session["status"] == "Ready")
}

impl AppDriver {
    /// Ctrl+Shift+N in the main window, then the new chat's window once its agent is ready.
    pub fn open_chat(&mut self) -> Result<ChatWindow> {
        let before = chat_windows(&self.state()?).len();
        self.press("ctrl-shift-n")?;
        self.chat_opened(before)
    }

    /// The chat window that opened after `before` others, once its agent is ready.
    pub fn chat_opened(&mut self, before: usize) -> Result<ChatWindow> {
        let state = self.wait_for("a chat window with its agent ready", |state| {
            let chats = chat_windows(state);
            chats.len() > before && chats.last().is_some_and(|chat| ready(state, chat))
        })?;
        let chat = chat_windows(&state).last().context("a chat window")?;
        let folder = chat["folder"]
            .as_str()
            .context("the chat's folder")?
            .to_owned();
        let window = AppWindow::wait_titled(self.child_id(), FIRST_TITLE)?
            .driven_by(self.pipe(), Some(folder.clone()));
        Ok(ChatWindow { window, folder })
    }
}

impl ChatWindow {
    /// What the driver reports of this window, and the whole state it came with.
    pub fn state(&self, app: &mut AppDriver) -> Result<(Value, Value)> {
        let state = app.state()?;
        let chat = self.find(&state).cloned();
        let chat = chat.with_context(|| format!("the chat window is gone: {state}"))?;
        Ok((chat, state))
    }

    /// This window's entry in `state`, while it is open.
    pub fn find<'a>(&self, state: &'a Value) -> Option<&'a Value> {
        chat_windows(state)
            .iter()
            .find(|chat| chat["folder"] == self.folder.as_str())
    }

    /// Click the centre of enabled control `id` in this window.
    pub fn click(&self, app: &mut AppDriver, id: &str) -> Result<()> {
        let (chat, _) = self.state(app)?;
        let (x, y) = center_of(&chat, id)?;
        self.window.click(x, y)?;
        thread::sleep(Duration::from_millis(120));
        Ok(())
    }

    /// Type `text` in the message box and send it, once Send has taken it.
    pub fn send(&self, app: &mut AppDriver, text: &str) -> Result<()> {
        self.click(app, "agent-prompt")?;
        self.window.type_text(text)?;
        app.wait_for("the typed message", |state| {
            self.find(state)
                .is_some_and(|chat| enabled(chat, "agent-send"))
        })?;
        self.click(app, "agent-send")
    }
}

/// Whether control `id` is drawn in `chat` and can be used.
pub fn enabled(chat: &Value, id: &str) -> bool {
    chat["controls"].as_array().is_some_and(|controls| {
        controls
            .iter()
            .any(|control| control["id"] == id && control["enabled"] == true)
    })
}

/// Whether control `id` is drawn in `chat`.
pub fn drawn(chat: &Value, id: &str) -> bool {
    chat["controls"]
        .as_array()
        .is_some_and(|controls| controls.iter().any(|control| control["id"] == id))
}
