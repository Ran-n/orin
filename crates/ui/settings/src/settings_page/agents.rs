/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 05:41:51.892327
+ Revised: 	2026/12/02 16:35:30.047438
*/

//! Settings › Agents: how Orin writes to agents. Whether the `@` file list leaves out what Git
//! ignores, whether the open file and its selected lines go with each message, and from how full
//! the agent's context the meter beside Send shows.

use super::setting;
use crate::shared::SharedAccess;
use crate::{
    controls::{ControlSpec, Emphasis, checkbox_with_help},
    settings_page::SettingsPage,
    theme,
};
use gpui::{AnyElement, Context, prelude::*};
use orin_settings::{AfterRestart, AgentChat, ContextFrom, HistoryAge};

mod keys;
mod launch;
pub mod launch_fields;
mod launch_wrapper;
mod reading;

/// One of the section's checkboxes: its control id, words, and the choice it turns on and off.
struct Checkbox {
    id: &'static str,
    label: &'static str,
    help: &'static str,
    choice: fn(&mut AgentChat) -> &mut bool,
}

const CHECKBOXES: [Checkbox; 3] = [
    Checkbox {
        id: "agents-leave-out-ignored",
        label: "Leave out files Git ignores",
        help: "When you type @ in the message box to mention a file, the list leaves out what \
               .gitignore and Git's other exclude files name, such as build output. Off lists \
               them too.",
        choice: |chat| &mut chat.mentions_leave_out_ignored,
    },
    Checkbox {
        id: "agents-send-open-file",
        label: "Send the open file with messages",
        help: "Each message tells the agent which file is open in the editor, shown above the \
               message box before you send. Press its × to leave it out of one message.",
        choice: |chat| &mut chat.send_open_file,
    },
    Checkbox {
        id: "agents-send-selection",
        label: "Send the selected lines with messages",
        help: "The lines selected in the open file go with the message too, their text and line \
               numbers (only the numbers past 64 KiB).",
        choice: |chat| &mut chat.send_selection,
    },
];

/// The context meter's thresholds, as the buttons name them.
const CONTEXT_CHOICES: [(ContextFrom, &str, &str); 4] = [
    (ContextFrom::Zero, "agents-context-from-0", "0%"),
    (ContextFrom::Quarter, "agents-context-from-25", "25%"),
    (ContextFrom::Half, "agents-context-from-50", "50%"),
    (ContextFrom::ThreeQuarters, "agents-context-from-75", "75%"),
];

/// How long past sessions stay in the history, as the buttons name it.
const HISTORY_CHOICES: [(HistoryAge, &str, &str); 5] = [
    (HistoryAge::Never, "agents-history-never", "Never"),
    (HistoryAge::OneDay, "agents-history-1", "1 day"),
    (HistoryAge::TwoDays, "agents-history-2", "2 days"),
    (HistoryAge::SevenDays, "agents-history-7", "7 days"),
    (HistoryAge::FourteenDays, "agents-history-14", "14 days"),
];

impl SettingsPage {
    pub(super) fn agents_settings(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        let mut rows: Vec<AnyElement> = CHECKBOXES
            .iter()
            .map(|checkbox| self.agents_checkbox(checkbox, cx))
            .collect();
        rows.push(self.send_key_setting(cx));
        rows.push(self.escape_checkbox(cx));
        rows.extend(self.reading_checkboxes(cx));
        rows.push(self.after_restart_checkbox(cx));
        rows.push(self.context_from_setting(cx));
        rows.push(self.history_age_setting(cx));
        rows.push(self.launch_setting(cx));
        rows
    }

    fn context_from_setting(&self, cx: &Context<Self>) -> AnyElement {
        setting(
            "Show context use from",
            "A ring beside Send shows how full the agent's context is once it passes this share, \
             for agents that report it. Near full, run the agent's /compact or start a new session.",
            theme::row()
                .gap_1()
                .children(CONTEXT_CHOICES.map(|choice| self.context_from_button(choice, cx)))
                .into_any_element(),
        )
    }

    /// Whether an interrupted session goes on after a restart: a checkbox over a two-way choice.
    fn after_restart_checkbox(&self, cx: &Context<Self>) -> AnyElement {
        let on = self.settings(cx).agent_chat.after_restart == AfterRestart::Continue;
        let control = ControlSpec::new("agents-continue-after-restart", &self.controls, cx)
            .enabled(!self.closing(cx))
            .checkbox(
                on,
                "Continue interrupted work after a restart",
                |view, _, cx| {
                    view.edit_settings(cx, |settings| {
                        let choice = &mut settings.agent_chat.after_restart;
                        *choice = match choice {
                            AfterRestart::Continue => AfterRestart::Wait,
                            AfterRestart::Wait => AfterRestart::Continue,
                        };
                    });
                    cx.notify();
                },
            );
        let help = "When Orin restarts, the sessions open in the project come back. One that was in \
                    the middle of a step is asked to continue where it left off; off, it waits for \
                    your next message.";
        checkbox_with_help(control, help, Vec::new()).into_any_element()
    }

    fn history_age_setting(&self, cx: &Context<Self>) -> AnyElement {
        setting(
            "Hide sessions from history after",
            "The history button beside + New agent lists the project's past sessions. One not used \
             for this long leaves the list; the agent keeps its conversation.",
            theme::row()
                .gap_1()
                .children(HISTORY_CHOICES.map(|choice| self.history_age_button(choice, cx)))
                .into_any_element(),
        )
    }

    fn history_age_button(
        &self,
        (value, id, label): (HistoryAge, &'static str, &'static str),
        cx: &Context<Self>,
    ) -> AnyElement {
        let chosen = self.settings(cx).agent_chat.hide_history_after == value;
        self.choice_button((id, label, chosen), cx, move |settings| {
            settings.agent_chat.hide_history_after = value
        })
    }

    /// One button of a choice among several, marked when it is the current one.
    pub(super) fn choice_button(
        &self,
        (id, label, chosen): (&'static str, &'static str, bool),
        cx: &Context<Self>,
        choose: impl Fn(&mut orin_settings::WorkspaceSettings) + 'static,
    ) -> AnyElement {
        ControlSpec::new(id, &self.controls, cx)
            .enabled(!self.closing(cx))
            .emphasis(if chosen {
                Emphasis::Selected
            } else {
                Emphasis::Normal
            })
            .text(label, move |view, _, cx| {
                view.edit_settings(cx, &choose);
                cx.notify();
            })
    }

    fn context_from_button(
        &self,
        (value, id, label): (ContextFrom, &'static str, &'static str),
        cx: &Context<Self>,
    ) -> AnyElement {
        let chosen = self.settings(cx).agent_chat.context_from == value;
        self.choice_button((id, label, chosen), cx, move |settings| {
            settings.agent_chat.context_from = value
        })
    }

    fn agents_checkbox(&self, checkbox: &'static Checkbox, cx: &Context<Self>) -> AnyElement {
        let mut chat = self.settings(cx).agent_chat.clone();
        let on = *(checkbox.choice)(&mut chat);
        let control = ControlSpec::new(checkbox.id, &self.controls, cx)
            .enabled(!self.closing(cx))
            .checkbox(on, checkbox.label, move |view, _, cx| {
                view.toggle_agent_choice(checkbox.choice, cx)
            });
        checkbox_with_help(control, checkbox.help, Vec::new()).into_any_element()
    }

    pub(super) fn toggle_agent_choice(
        &mut self,
        choice: fn(&mut AgentChat) -> &mut bool,
        cx: &mut Context<Self>,
    ) {
        self.edit_settings(cx, |settings| {
            let on = choice(&mut settings.agent_chat);
            *on = !*on;
        });
        cx.notify();
    }
}
