/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 05:58:35.193245
+ Revised: 	2026/12/02 16:35:31.348195
*/

//! Closing a chat window ends its chat: its engine stops and its folder goes. While the agent is
//! in the middle of a turn, or a message waits unsent, the window asks first, in a strip under its
//! title bar: End chat, or Keep chatting. A quit closes every chat window without asking, through
//! the main window's shutdown.

use super::ChatWindow;
use crate::{
    assets::Icon,
    controls::{ControlSpec, Emphasis, icon},
    shared::SharedAccess,
    theme,
    widgets::{banner, banner_text},
};
use gpui::{AnyElement, Context, Window, prelude::*};

const WORKING: &str = "Orin is still working on this chat. Closing the window ends it.";
const UNSENT: &str = "This chat has a message not sent yet. Closing the window ends the chat.";
pub(super) const END_ID: &str = "chat-end";
pub(super) const KEEP_ID: &str = "chat-keep";

/// Whether the window waits for the user to say the chat may end.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Asking {
    #[default]
    Nothing,
    ToEnd,
}

/// Whether the chat would lose something by ending now: a turn under way or an unsent message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum InUse {
    Yes,
    No,
}

/// What closing the window does next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CloseStep {
    /// Ask first, in the strip.
    Ask,
    /// End the chat, which closes the window.
    End,
}

/// What a press of the window's close button does: a chat in use asks first; asked once, the
/// next press ends it, as End chat does.
pub(super) fn close_step(in_use: InUse, asking: Asking) -> CloseStep {
    if in_use == InUse::Yes && asking == Asking::Nothing {
        CloseStep::Ask
    } else {
        CloseStep::End
    }
}

impl ChatWindow {
    /// The window was asked to close; it closes once its chat has ended, so `false` either way.
    /// While Orin quits, it closes at once with the others.
    pub(super) fn should_close(&mut self, cx: &mut Context<Self>) -> bool {
        if self.closing(cx) {
            return true;
        }
        let list = self.list.read(cx);
        let in_use = if list.chat_in_use(&self.folder, cx) {
            InUse::Yes
        } else {
            InUse::No
        };
        match close_step(in_use, self.asking) {
            CloseStep::Ask => {
                self.asking = Asking::ToEnd;
                cx.notify();
            }
            CloseStep::End => self.end_chat(cx),
        }
        false
    }

    /// End the chat; the workspace closes the window once the list says it has ended.
    fn end_chat(&mut self, cx: &mut Context<Self>) {
        self.asking = Asking::Nothing;
        let folder = self.folder.clone();
        self.list.update(cx, |list, cx| list.end_chat(&folder, cx));
    }

    /// The strip asking whether the chat may end, while it asks.
    pub(super) fn close_question(&self, cx: &Context<Self>) -> Option<AnyElement> {
        if self.asking != Asking::ToEnd {
            return None;
        }
        let working = self
            .view(cx)
            .is_some_and(|view| view.read(cx).snapshot.is_busy());
        let words = if working { WORKING } else { UNSENT };
        let colors = theme::colors();
        let controls = self.controls(cx);
        let end = ControlSpec::new(END_ID, &controls, cx)
            .emphasis(Emphasis::Danger)
            .single_press()
            .text("End chat", |chat: &mut Self, _: &mut Window, cx| {
                chat.end_chat(cx)
            });
        let keep = ControlSpec::new(KEEP_ID, &controls, cx).text(
            "Keep chatting",
            |chat: &mut Self, _, cx| {
                chat.asking = Asking::Nothing;
                cx.notify();
            },
        );
        let strip = banner(colors.raised, colors.text)
            .border_b_1()
            .border_color(gpui::rgb(colors.border))
            .child(icon(Icon::Info, colors.warning))
            .child(banner_text(words.to_owned()))
            .child(keep)
            .child(end);
        Some(strip.into_any_element())
    }
}
