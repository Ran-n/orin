// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 05:41:49.725089
//+ Revised: 	2026/11/30 05:41:49.725089
// -----------------------------------------------------------------------------

//! The agent's slash commands (`available_commands_update`): each update carries the whole list,
//! which replaces the last one. What is kept is bounded, so a misbehaving adapter can't grow it.

use super::Malformed;
use crate::{AgentSnapshot, AvailableCommand, limits::label, state::MAX_COMMANDS};
use anyhow::Result;
use serde_json::Value;

pub(in crate::updates) fn commands(state: &mut AgentSnapshot, update: &Value) -> Result<()> {
    let offered = update["availableCommands"]
        .as_array()
        .ok_or(Malformed("Agent commands update has no commands."))?;
    let named: Vec<AvailableCommand> = offered.iter().filter_map(command).collect();
    let nameless = offered.len() - named.len();
    if nameless > 0 {
        tracing::warn!(target: "orin::agents", nameless, "agent commands without a name skipped");
    }
    state.commands = named.into_iter().take(MAX_COMMANDS).collect();
    tracing::debug!(
        target: "orin::agents",
        offered = offered.len(),
        kept = state.commands.len(),
        "agent commands updated"
    );
    Ok(())
}

/// One offered command; `None` for one without a name. A leading `/` is dropped, as Orin adds
/// its own.
fn command(entry: &Value) -> Option<AvailableCommand> {
    let name = entry["name"].as_str()?.trim().trim_start_matches('/');
    if name.is_empty() {
        return None;
    }
    Some(AvailableCommand {
        name: label(name),
        description: label(entry["description"].as_str().unwrap_or_default()),
        hint: entry["input"]["hint"]
            .as_str()
            .filter(|hint| !hint.trim().is_empty())
            .map(label),
    })
}
