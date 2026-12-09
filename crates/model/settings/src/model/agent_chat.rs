/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 05:41:51.763244
+ Revised: 	2026/12/02 16:35:26.015297
*/

//! How Orin writes to agents (Settings › Agents), remembered between runs.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct AgentChat {
    /// The `@` file list leaves out what Git ignores, as the Claude Code extension's
    /// `respectGitIgnore` does; on by default.
    pub mentions_leave_out_ignored: bool,
    /// The file open in the editor goes with each message as a link, as the extension's
    /// `attachOpenFile` does; on by default.
    pub send_open_file: bool,
    /// The lines selected in it go too, as the extension's `attachSelection` does; on by default.
    pub send_selection: bool,
    /// How full the agent's context must be before the meter beside Send shows, as the
    /// extension's `contextUsageThreshold`; half by default.
    pub context_from: ContextFrom,
    /// How long a session may go unused before the history button stops listing it, as the
    /// extension's `archiveInactiveSessions`; 14 days by default.
    pub hide_history_after: HistoryAge,
    /// What a session whose step a restart of Orin cut off does once it is back, as the
    /// extension's `continueAfterReload`; it goes on by default.
    pub after_restart: AfterRestart,
    /// Which key sends a message, as the extension's `useCtrlEnterToSend`; Enter by default.
    pub send_key: SendKey,
    /// What Escape does in the message box while the agent works, as the extension's
    /// `escapeStopsClaude`; it stops the agent by default.
    pub escape: EscapeKey,
    /// Where the conversation goes when a message is sent, as the extension's
    /// `scrollToBottomOnSend`; to its end by default.
    pub on_send: SendScroll,
    /// Whether the message stays pinned above its reply, as the extension's `pinPrompt`; pinned
    /// by default.
    pub pin_prompt: PinPrompt,
    /// Every step, or only messages and replies, as the extension's `focusView`; every step by
    /// default.
    pub conversation_view: ConversationView,
    /// Whether messages show their times and each new day is marked, as the extension's
    /// `showMessageTimestamps`; shown by default.
    pub message_times: MessageTimes,
    /// Whether the open documents are saved before a message goes, as the extension's
    /// `autosave`; saved by default.
    pub before_send: BeforeSend,
}

pub use keys::{BeforeSend, EscapeKey, SendKey};
pub use reading::{ConversationView, MessageTimes, PinPrompt, SendScroll};

mod keys;
mod reading;

/// What a session interrupted by a restart of Orin does once it is back.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AfterRestart {
    /// It is asked to continue where it left off.
    #[default]
    Continue,
    /// It waits for the next message.
    Wait,
}

/// How long a past session stays in the history after it was last active.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum HistoryAge {
    Never,
    OneDay,
    TwoDays,
    SevenDays,
    #[default]
    FourteenDays,
}

impl HistoryAge {
    pub const ALL: [Self; 5] = [
        Self::Never,
        Self::OneDay,
        Self::TwoDays,
        Self::SevenDays,
        Self::FourteenDays,
    ];

    /// How long a session is kept unused; `None` keeps it for ever.
    pub fn age(self) -> Option<std::time::Duration> {
        let days = match self {
            Self::Never => return None,
            Self::OneDay => 1,
            Self::TwoDays => 2,
            Self::SevenDays => 7,
            Self::FourteenDays => 14,
        };
        Some(std::time::Duration::from_secs(days * 24 * 60 * 60))
    }
}

/// The fill past which the context meter shows: 0% shows it from the first report.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ContextFrom {
    Zero,
    Quarter,
    #[default]
    Half,
    ThreeQuarters,
}

impl ContextFrom {
    pub const ALL: [Self; 4] = [Self::Zero, Self::Quarter, Self::Half, Self::ThreeQuarters];

    /// The threshold in whole per cent.
    pub fn percent(self) -> u64 {
        match self {
            Self::Zero => 0,
            Self::Quarter => 25,
            Self::Half => 50,
            Self::ThreeQuarters => 75,
        }
    }

    /// Whether a context `percent` full shows the meter: above the threshold, or from the first
    /// report at 0%.
    pub fn shows(self, percent: u64) -> bool {
        self == Self::Zero || percent > self.percent()
    }
}

impl Default for AgentChat {
    fn default() -> Self {
        Self {
            mentions_leave_out_ignored: true,
            send_open_file: true,
            send_selection: true,
            context_from: ContextFrom::default(),
            hide_history_after: HistoryAge::default(),
            after_restart: AfterRestart::Continue,
            send_key: SendKey::default(),
            escape: EscapeKey::default(),
            on_send: SendScroll::default(),
            pin_prompt: PinPrompt::default(),
            conversation_view: ConversationView::default(),
            message_times: MessageTimes::default(),
            before_send: BeforeSend::default(),
        }
    }
}
