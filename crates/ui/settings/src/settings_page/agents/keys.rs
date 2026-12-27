/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:21.032519
+ Revised: 	2026/12/27 04:09:32.261342
*/

//! Settings › Agents' message box keys: Enter or Ctrl+Enter to send, and whether Escape stops the
//! agent.

use super::super::setting;
use crate::{
    controls::{ControlSpec, checkbox_with_help},
    settings_page::SettingsPage,
    shared::SharedAccess,
    texts::agents as texts,
    theme,
};
use gpui::{AnyElement, Context, prelude::*};
use orin_settings::{EscapeKey, SendKey};

/// The send keys, as the buttons name them.
const SEND_CHOICES: [(SendKey, &str, &str); 2] = [
    (SendKey::Enter, "agents-send-enter", "Enter"),
    (SendKey::CtrlEnter, "agents-send-ctrl-enter", WITH_CTRL),
];
const WITH_CTRL: &str = if cfg!(target_os = "macos") {
    "Cmd+Enter"
} else {
    "Ctrl+Enter"
};

impl SettingsPage {
    pub(super) fn send_key_setting(&self, cx: &Context<Self>) -> AnyElement {
        setting(
            texts::send_with(),
            texts::send_with_help(WITH_CTRL),
            theme::row()
                .gap_1()
                .children(SEND_CHOICES.map(|choice| self.send_key_button(choice, cx)))
                .into_any_element(),
        )
    }

    fn send_key_button(
        &self,
        (value, id, label): (SendKey, &'static str, &'static str),
        cx: &Context<Self>,
    ) -> AnyElement {
        let chosen = self.settings(cx).agent_chat.send_key == value;
        self.choice_button((id, label, chosen), cx, move |settings| {
            settings.agent_chat.send_key = value
        })
    }

    /// Whether Escape in the message box stops the agent: a checkbox over a two-way choice.
    pub(super) fn escape_checkbox(&self, cx: &Context<Self>) -> AnyElement {
        let on = self.settings(cx).agent_chat.escape == EscapeKey::Stops;
        let control = ControlSpec::new("agents-escape-stops", &self.controls, cx)
            .enabled(!self.closing(cx))
            .checkbox(on, texts::escape_stops(), |view, _, cx| {
                view.edit_settings(cx, |settings| {
                    let escape = &mut settings.agent_chat.escape;
                    *escape = match escape {
                        EscapeKey::Stops => EscapeKey::ClosesMenus,
                        EscapeKey::ClosesMenus => EscapeKey::Stops,
                    };
                });
                cx.notify();
            });
        checkbox_with_help(control, texts::escape_stops_help(), Vec::new()).into_any_element()
    }
}
