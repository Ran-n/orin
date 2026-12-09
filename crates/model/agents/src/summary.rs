/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 14:19:29.269802
+ Revised: 	2026/12/02 16:35:24.881430
*/

//! What a session needs from the developer at a glance: its group, its task, and one line about
//! what it is doing. Pure functions of the snapshot, so they are tested without a window.

use crate::{
    model::{AgentSnapshot, AgentStatus, MessageRole},
    text::first_line,
};

use std::time::SystemTime;

/// The most of a permission's title or a failure the one-line summary shows.
pub(crate) const SUMMARY_LIMIT: usize = 200;

/// The longest task title, in characters, before it is cut with "…".
pub const TASK_TITLE_LENGTH: usize = 60;

/// How sessions are grouped in the agents list, in display order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AgentGroup {
    /// Waiting on the developer: a permission, a sign-in, or a failure to look at.
    NeedsYou,
    Working,
    Ready,
}

impl AgentGroup {
    pub const ALL: [Self; 3] = [Self::NeedsYou, Self::Working, Self::Ready];

    pub fn title(self) -> &'static str {
        match self {
            Self::NeedsYou => "Needs you",
            Self::Working => "Working",
            Self::Ready => "Ready",
        }
    }
}

impl AgentStatus {
    pub fn group(self) -> AgentGroup {
        match self {
            Self::WaitingPermission | Self::AuthRequired | Self::Failed => AgentGroup::NeedsYou,
            Self::Starting | Self::Working | Self::Cancelling => AgentGroup::Working,
            Self::Ready | Self::Stopped => AgentGroup::Ready,
        }
    }
}

/// "1 file", "3 files".
fn files(count: usize) -> String {
    match count {
        1 => "1 file".to_owned(),
        count => format!("{count} files"),
    }
}

impl AgentSnapshot {
    /// How many messages the conversation held once the turn's own message was in it: a call made
    /// after fewer belongs to an earlier turn.
    fn turn_start(&self) -> usize {
        self.messages
            .iter()
            .rposition(|message| message.role == MessageRole::User)
            .map_or(0, |index| index + 1)
    }

    /// When the latest turn was started by the developer's message, if that is known.
    pub fn turn_started(&self) -> Option<SystemTime> {
        self.messages
            .iter()
            .rev()
            .find(|message| message.role == MessageRole::User)?
            .started
    }

    /// The name the user gave the session, else the agent's, else the first line of the
    /// developer's first message; `None` before there is any.
    pub fn task_title(&self) -> Option<String> {
        if let Some(title) = self.title.as_ref().or(self.agent_title.as_ref()) {
            return Some(first_line(title, TASK_TITLE_LENGTH));
        }
        let first = self
            .messages
            .iter()
            .find(|message| message.role == MessageRole::User)?;
        let title = first_line(&first.text, TASK_TITLE_LENGTH);
        (!title.is_empty()).then_some(title)
    }

    /// One line on what the session is doing or what it needs.
    pub fn summary(&self) -> String {
        let changed = self.files_to_review();
        match self.status {
            AgentStatus::WaitingPermission => match self.pending_permissions.first() {
                Some(permission) => {
                    format!("Asks: {}", first_line(&permission.title, SUMMARY_LIMIT))
                }
                None => "Asks for permission".to_owned(),
            },
            AgentStatus::AuthRequired => "Sign-in needed".to_owned(),
            AgentStatus::Failed => match &self.error {
                Some(error) => format!("Stopped: {}", first_line(error, SUMMARY_LIMIT)),
                None => "Stopped".to_owned(),
            },
            // An earlier session has its id before it is open again.
            AgentStatus::Starting if self.session_id.is_some() => "Reopening…".to_owned(),
            AgentStatus::Starting => "Starting…".to_owned(),
            AgentStatus::Working | AgentStatus::Cancelling => self.current_step(changed),
            AgentStatus::Ready | AgentStatus::Stopped if changed > 0 => {
                format!("{} to review", files(changed))
            }
            AgentStatus::Ready | AgentStatus::Stopped => "Waiting for your intention".to_owned(),
        }
    }

    /// The title of this turn's newest tool call, or "Thinking…" before it makes one, and how many
    /// files changed so far.
    fn current_step(&self, changed: usize) -> String {
        let step = self
            .tool_calls
            .last()
            .filter(|call| call.after_message >= self.turn_start())
            .map(|call| first_line(&call.title, usize::MAX))
            .filter(|title| !title.is_empty())
            .unwrap_or_else(|| "Thinking…".to_owned());
        if changed == 0 {
            step
        } else {
            format!("{step} · {}", files(changed))
        }
    }
}
