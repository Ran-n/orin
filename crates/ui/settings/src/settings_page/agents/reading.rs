/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:21.164414
+ Revised: 	2026/12/27 04:09:32.679695
*/

//! Settings › Agents' reading choices: whether sending scrolls the conversation to its end,
//! whether a message stays pinned above its reply, the focus view, and the message times.

use crate::{
    controls::{ControlSpec, checkbox_with_help},
    settings_page::SettingsPage,
    shared::SharedAccess,
    texts::reading as texts,
};
use gpui::{AnyElement, Context, SharedString, prelude::*};
use orin_settings::{AgentChat, BeforeSend, ConversationView, MessageTimes, PinPrompt, SendScroll};

/// One of the two-way choices drawn as a checkbox: its control id, its texts, whether it is on, and
/// the change a click makes.
struct Toggle {
    id: &'static str,
    label: fn() -> &'static str,
    help: fn() -> SharedString,
    on: fn(&AgentChat) -> bool,
    flip: fn(&mut AgentChat),
}

/// The key that switches the focus view, unless another is chosen in Settings › Keyboard.
const FOCUS_VIEW_KEY: &str = if cfg!(target_os = "macos") {
    "Ctrl+Option+F"
} else {
    "Ctrl+Alt+F"
};

const TOGGLES: [Toggle; 5] = [
    Toggle {
        id: "agents-scroll-on-send",
        label: texts::scroll_on_send,
        help: || texts::scroll_on_send_help().into(),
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
        label: texts::pin_message,
        help: || texts::pin_message_help().into(),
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
        label: texts::focus_view,
        help: || texts::focus_view_help(FOCUS_VIEW_KEY).into(),
        on: |chat| chat.conversation_view == ConversationView::Focus,
        flip: |chat| chat.conversation_view = chat.conversation_view.toggled(),
    },
    Toggle {
        id: "agents-save-before-send",
        label: texts::save_before_send,
        help: || texts::save_before_send_help().into(),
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
        label: texts::message_times,
        help: || texts::message_times_help().into(),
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
            .checkbox(on, (toggle.label)(), move |view, _, cx| {
                view.edit_settings(cx, |settings| (toggle.flip)(&mut settings.agent_chat));
                cx.notify();
            });
        checkbox_with_help(control, (toggle.help)(), Vec::new()).into_any_element()
    }
}
