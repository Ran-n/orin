/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.261763
+ Revised: 	2026/12/02 16:35:20.261763
*/

//! Reading the conversation (Settings › Agents): where it scrolls when a message is sent, and
//! whether the message stays pinned above its reply.

use serde::{Deserialize, Serialize};

/// Where the conversation goes when a message is sent.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SendScroll {
    /// To its end, following the reply as it comes.
    #[default]
    ToEnd,
    /// It stays where it was.
    Stay,
}

/// How much of a conversation shows: everything, or only messages and replies (the focus view).
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ConversationView {
    #[default]
    Full,
    /// Tool calls, reasoning and notices fold into one line per turn.
    Focus,
}

impl ConversationView {
    /// The other view, as the toggle switches to it.
    pub fn toggled(self) -> Self {
        match self {
            Self::Full => Self::Focus,
            Self::Focus => Self::Full,
        }
    }
}

/// Whether each message shows when it was sent, and each new day is marked.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MessageTimes {
    #[default]
    Shown,
    Hidden,
}

/// Whether a message is pinned at the top while its reply is read.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PinPrompt {
    #[default]
    Pin,
    Off,
}
