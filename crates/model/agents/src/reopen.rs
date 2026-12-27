/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:49:27.523114
+ Revised: 	2026/12/27 03:43:37.004528
*/

//! Opening an earlier session again: what the agent announced it can do (ACP
//! `agentCapabilities.loadSession`, and `sessionCapabilities.resume`), and how a session starts.
//!
//! Doesn't own: sending the request (`engine/inbound.rs`) or what its answer does
//! (`engine/responses.rs`).

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The start of what a session that couldn't be opened again says, in English only. Whether that is
/// why a session failed is `AgentSnapshot::reopen_failed`, which answers in every language.
pub const REOPEN_FAILED: &str = "Couldn't reopen this session: ";

/// How the agent can open one of its sessions again, preferring a load, which replays the
/// conversation, to a resume, which goes on without showing it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Reopen {
    Load,
    Resume,
    /// Neither: a closed session of this agent can't be offered again.
    #[default]
    None,
}

impl Reopen {
    /// Whether the agent can open the session again at all.
    pub fn can(self) -> bool {
        self != Self::None
    }

    /// What `initialize`'s `agentCapabilities` announce.
    pub(crate) fn announced(capabilities: &Value) -> Self {
        if capabilities["loadSession"] == true {
            Self::Load
        } else if capabilities["sessionCapabilities"]["resume"].is_object() {
            Self::Resume
        } else {
            Self::None
        }
    }
}

/// How a session starts: a new one, or an earlier one by its id, loaded or resumed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Start {
    #[default]
    New,
    Load(String),
    Resume(String),
}

impl Start {
    /// The way to start `session` again as `reopen` allows; `None` when the agent can't.
    pub fn again(reopen: Reopen, session: String) -> Option<Self> {
        match reopen {
            Reopen::Load => Some(Self::Load(session)),
            Reopen::Resume => Some(Self::Resume(session)),
            Reopen::None => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn unit_a_load_is_preferred_to_a_resume_and_neither_is_none() {
        let both = json!({"loadSession":true,"sessionCapabilities":{"resume":{}}});
        assert_eq!(Reopen::announced(&both), Reopen::Load);
        let resume = json!({"loadSession":false,"sessionCapabilities":{"resume":{}}});
        assert_eq!(Reopen::announced(&resume), Reopen::Resume);
        for neither in [
            json!({}),
            json!({"loadSession":"yes"}),
            json!({"sessionCapabilities":{"resume":true}}),
        ] {
            assert_eq!(Reopen::announced(&neither), Reopen::None, "{neither}");
        }
        assert_eq!(Start::again(Reopen::None, "s".into()), None);
        assert_eq!(
            Start::again(Reopen::Resume, "s".into()),
            Some(Start::Resume("s".into()))
        );
    }
}
