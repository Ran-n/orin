// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 14:27:03.060273
//+ Revised: 	2026/11/25 19:50:55.138276
// -----------------------------------------------------------------------------

//! The agents a setting may name. A name this version doesn't know is a newer Orin's: it can't be
//! the selected agent, but the options remembered for it are kept.

use super::lenient::unknown;
use serde::{Deserialize, Deserializer};

/// The ids of the agents Orin knows.
pub const AGENT_IDS: [&str; 3] = ["claude", "codex", "gemini"];
/// The agent a new session uses until the user picks another.
pub(super) const DEFAULT_AGENT: &str = "codex";

/// Whether `id` names an agent Orin knows.
pub(super) fn is_known(id: &str) -> bool {
    AGENT_IDS.contains(&id)
}

/// The selected agent, or the default for one this version doesn't know.
pub(super) fn known_agent<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let id = String::deserialize(deserializer)?;
    if is_known(&id) {
        return Ok(id);
    }
    unknown(&id.into());
    Ok(DEFAULT_AGENT.into())
}
