/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 05:58:36.789214
+ Revised: 	2026/12/02 16:35:31.384074
*/

//! Opening a chat's window: where the last chat window was (720 × 800 the first time), with the
//! keyboard in its message box, remembering where it is moved to, and asking before it closes.

use super::{ChatWindow, closing::Asking, title::window_title};
use crate::{
    agent_list::AgentList,
    placement::{self, Placement, Shown},
    shared::{Shared, SharedAccess},
    test_window::Runner,
    window_opening::{Opening, settle, window_options},
    workspace::Workspace,
};
use gpui::{App, AppContext, Context, Entity, WeakEntity, Window, WindowHandle};
use std::path::PathBuf;

/// The title a chat window opens with, before anything is said.
const FIRST_TITLE: &str = "Orin — Chat";

/// What a chat window is made of.
pub struct ChatParts {
    pub shared: Entity<Shared>,
    pub workspace: WeakEntity<Workspace>,
    pub list: Entity<AgentList>,
    /// The folder of the chat it shows.
    pub folder: PathBuf,
    pub runner: Runner,
}

/// Open the window of the chat in `parts.folder`.
pub fn open_chat_window(parts: ChatParts, cx: &mut App) -> gpui::Result<WindowHandle<ChatWindow>> {
    let placement = Placement::of_chat(&parts.shared.read(cx).settings);
    let opening = Opening {
        placement,
        title: FIRST_TITLE,
        runner: parts.runner,
    };
    let options = window_options(opening, cx);
    cx.open_window(options, move |window, cx| {
        settle(placement, window, cx);
        cx.new(|cx| ChatWindow::new(parts, window, cx))
    })
}

impl ChatWindow {
    fn new(parts: ChatParts, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let chat = Self {
            shared: parts.shared,
            workspace: parts.workspace,
            list: parts.list,
            folder: parts.folder,
            asking: Asking::Nothing,
            title: window_title(None),
            width: 0.,
        };
        chat.take_the_keyboard(window, cx);
        Self::ask_before_closing(window, cx);
        // A moved or resized window is remembered as soon as it happens.
        cx.observe_window_bounds(window, |chat, window, cx| chat.remember_place(window, cx))
            .detach();
        chat
    }

    /// Put the keyboard in the message box, so the first message can be typed at once.
    fn take_the_keyboard(&self, window: &mut Window, cx: &Context<Self>) {
        if let Some(view) = self.view(cx) {
            window.focus(&view.read(cx).composer.read(cx).focus);
        }
    }

    /// Closing the window ends the chat, asking first while it is in use.
    fn ask_before_closing(window: &mut Window, cx: &mut Context<Self>) {
        let chat = cx.weak_entity();
        window.on_window_should_close(cx, move |_, cx| {
            chat.update(cx, |chat, cx| chat.should_close(cx))
                .unwrap_or_else(|error| {
                    tracing::debug!(target: "orin::desktop", %error, "a chat window closed after its chat");
                    true
                })
        });
    }

    /// Remember where the window is, for the next chat window.
    fn remember_place(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.closing(cx) {
            return;
        }
        let before = Placement::of_chat(self.settings(cx));
        let shown = Shown {
            bounds: window.window_bounds(),
            visibility: placement::visibility(window),
            scale: window.scale_factor(),
        };
        let now = before.after(shown);
        if now != before || self.settings(cx).chat_window.is_none() {
            self.edit_settings(cx, |settings| now.store_chat(settings));
        }
    }
}
