/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 03:18:52.220191
+ Revised: 	2026/12/02 16:35:27.593443
*/

//! Whether a session's option chips can change now, and what holds them when they can't: a turn
//! running (only the model's menu opens, to say why the other engines' models wait), the session
//! getting ready, the conversation moving to another engine, or the session over.

use crate::agent_view::SwitchTarget;
use orin_agents::{AgentSnapshot, AgentStatus, ConfigOption};

/// Whether the session's options can change now, and what holds them when they can't.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Changes {
    Open,
    /// A turn is running: the model's menu opens to say why the models wait.
    Busy,
    /// The session is getting ready.
    Waiting,
    /// The conversation is moving to another engine.
    Switching,
    /// The session has ended.
    Over,
}

impl Changes {
    /// For a session in the state `snapshot` shows, moving to `switching` when it is.
    pub(super) fn of(snapshot: &AgentSnapshot, switching: Option<&SwitchTarget>) -> Self {
        match snapshot.status {
            _ if switching.is_some() => Self::Switching,
            _ if snapshot.takes_options() => Self::Open,
            AgentStatus::Failed | AgentStatus::Stopped => Self::Over,
            _ if snapshot.is_busy() => Self::Busy,
            _ => Self::Waiting,
        }
    }

    /// Whether `option`'s chip opens its menu: any while the session takes choices, and the
    /// model's while a turn runs, where the models greyed say why.
    pub(super) fn opens(self, option: &ConfigOption) -> bool {
        self == Self::Open || (self == Self::Busy && option.is_model())
    }
}
