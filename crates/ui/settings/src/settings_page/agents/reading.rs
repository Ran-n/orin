/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:21.164414
+ Revised: 	2026/12/25 02:27:38.240484
*/

//! Settings › Agents' reading choices: whether sending scrolls the conversation to its end,
//! whether a message stays pinned above its reply, the focus view, and the message times.

use crate::{
    controls::{ControlSpec, checkbox_with_help},
    settings_page::SettingsPage,
    shared::SharedAccess,
};
use gpui::{AnyElement, Context, prelude::*};
use orin_settings::{AgentChat, BeforeSend, ConversationView, MessageTimes, PinPrompt, SendScroll};

/// One of the two-way choices drawn as a checkbox: its control id, words, whether it is on, and
/// the change a click makes.
struct Toggle {
    id: &'static str,
    label: &'static str,
    help: &'static str,
    on: fn(&AgentChat) -> bool,
    flip: fn(&mut AgentChat),
}

const TOGGLES: [Toggle; 5] = [
    Toggle {
        id: "agents-scroll-on-send",
        label: "Scroll to the end when sending",
        help: "Sending a message shows the end of the conversation and follows the reply, wherever \
               you had scrolled to. Off, the conversation stays where it was.",
        on: |chat| chat.on_send == SendScroll::ToEnd,
        flip: |chat| {
            chat.on_send = match chat.on_send {
                SendScroll::ToEnd => SendScroll::Stay,
                SendScroll::Stay => SendScroll::ToEnd,
            }
        },
    },
    Toggle {
        id: "agents-pin-prompt",
        label: "Pin the message above its reply",
        help: "While you read a reply whose message has scrolled out of view, the message stays \
               at the top of the conversation, cut to two lines; a click on it scrolls back to it.",
        on: |chat| chat.pin_prompt == PinPrompt::Pin,
        flip: |chat| {
            chat.pin_prompt = match chat.pin_prompt {
                PinPrompt::Pin => PinPrompt::Off,
                PinPrompt::Off => PinPrompt::Pin,
            }
        },
    },
    Toggle {
        id: "agents-focus-view",
        label: "Focus view: only messages and replies",
        help: if cfg!(target_os = "macos") {
            "Each turn's tool calls, reasoning and notices fold into one line, \"12 steps\", or what \
             runs now while the agent works; a click opens them. Ctrl+Option+F or the \
             conversation's … menu switch it too."
        } else {
            "Each turn's tool calls, reasoning and notices fold into one line, \"12 steps\", or what \
             runs now while the agent works; a click opens them. Ctrl+Alt+F or the conversation's … \
             menu switch it too."
        },
        on: |chat| chat.conversation_view == ConversationView::Focus,
        flip: |chat| chat.conversation_view = chat.conversation_view.toggled(),
    },
    Toggle {
        id: "agents-save-before-send",
        label: "Save open files before sending",
        help: "Before a message goes to an agent, every open file of the project with unsaved \
               edits is saved, so the agent reads what you see. A file changed on disk since you \
               opened it holds the message until you save or reload it.",
        on: |chat| chat.before_send == BeforeSend::SaveFiles,
        flip: |chat| {
            chat.before_send = match chat.before_send {
                BeforeSend::SaveFiles => BeforeSend::SendAtOnce,
                BeforeSend::SendAtOnce => BeforeSend::SaveFiles,
            }
        },
    },
    Toggle {
        id: "agents-message-times",
        label: "Show message times",
        help: "Each message shows when it was sent, and a line marks each new day (Today, \
               Yesterday, or the date). Off, neither is drawn.",
        on: |chat| chat.message_times == MessageTimes::Shown,
        flip: |chat| {
            chat.message_times = match chat.message_times {
                MessageTimes::Shown => MessageTimes::Hidden,
                MessageTimes::Hidden => MessageTimes::Shown,
            }
        },
    },
];

impl SettingsPage {
    pub(super) fn reading_checkboxes(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        TOGGLES
            .iter()
            .map(|toggle| self.reading_checkbox(toggle, cx))
            .collect()
    }

    fn reading_checkbox(&self, toggle: &'static Toggle, cx: &Context<Self>) -> AnyElement {
        let on = (toggle.on)(&self.settings(cx).agent_chat);
        let control = ControlSpec::new(toggle.id, &self.controls, cx)
            .enabled(!self.closing(cx))
            .checkbox(on, toggle.label, move |view, _, cx| {
                view.edit_settings(cx, |settings| (toggle.flip)(&mut settings.agent_chat));
                cx.notify();
            });
        checkbox_with_help(control, toggle.help, Vec::new()).into_any_element()
    }
}
