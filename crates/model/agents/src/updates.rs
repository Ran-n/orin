/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 17:35:21.803720
+ Revised: 	2026/12/27 03:43:38.510159
*/

//! `session/update` notifications: what the agent says, does, plans and offers.

mod commands;
mod replay;
mod tools;
mod usage;

use commands::commands;
pub(super) use tools::tool_update;
#[cfg(test)]
pub(super) use tools::{MAX_CHANGED_FILES, MAX_TOOL_PATHS};
use usage::usage;

use anyhow::Result;
use serde_json::Value;

use super::{
    AgentSnapshot, MessageRole, PlanEntry, limits::label, options, state::MAX_PLAN_ENTRIES,
    texts::conversation as texts,
};

/// The option category that holds the session's mode.
const MODE: &str = "mode";

/// An update the agent sent in a shape Orin can't read. It says nothing about the session's
/// health, so it is skipped rather than ending the conversation.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub(super) struct Malformed(&'static str);

/// Apply one `session/update`, skipping a malformed one with a warning. Only a limit the
/// conversation has reached is returned as an error, because the session can't go on past it.
pub(super) fn apply_or_skip(state: &mut AgentSnapshot, params: &Value) -> Result<()> {
    match apply(state, params) {
        Err(error) if error.is::<Malformed>() => {
            tracing::warn!(target: "orin::agents", reason = %error, "malformed agent update skipped");
            Ok(())
        }
        result => result,
    }
}

pub(super) fn apply(state: &mut AgentSnapshot, params: &Value) -> Result<()> {
    if params["sessionId"].as_str() != state.session_id.as_deref() {
        return Err(Malformed("Agent update belongs to an unknown session.").into());
    }
    let update = &params["update"];
    let kind = update["sessionUpdate"]
        .as_str()
        .ok_or(Malformed("Agent update has no type."))?;
    match kind {
        "agent_message_chunk" => chunk(state, MessageRole::Agent, update),
        "agent_thought_chunk" => chunk(state, MessageRole::Thought, update),
        "user_message_chunk" if state.replaying => {
            replay::user_chunk(state, &content_text(&update["content"]));
        }
        "user_message_chunk" => {} // Orin already recorded the user's outgoing text.
        "tool_call" | "tool_call_update" => tool_update(state, update)?,
        "plan" => plan(state, update)?,
        "config_option_update" => offer_options(state, &update["configOptions"])?,
        "current_mode_update" => current_mode(state, update),
        "available_commands_update" => commands(state, update)?,
        "usage_update" => usage(state, update)?,
        "session_info_update" => session_info(state, update),
        _ => tracing::debug!("received an optional ACP update outside the supported baseline"),
    }
    Ok(())
}

/// The update kinds that add to the conversation, which a handoff's turn keeps out of it.
const CONVERSATION: [&str; 5] = [
    "agent_message_chunk",
    "agent_thought_chunk",
    "tool_call",
    "tool_call_update",
    "plan",
];

/// Whether the update `params` carries adds to the conversation (what the agent says, thinks,
/// does or plans) rather than to the session's options, commands or usage.
pub(super) fn is_conversation(params: &Value) -> bool {
    let kind = params["update"]["sessionUpdate"].as_str();
    kind.is_some_and(|kind| CONVERSATION.contains(&kind))
}

/// The agent's name for the session: a title sets it, `null` clears it, and a report without
/// one leaves it.
fn session_info(state: &mut AgentSnapshot, update: &Value) {
    let Some(title) = update.get("title") else {
        return;
    };
    let title = title
        .as_str()
        .map(str::trim)
        .filter(|title| !title.is_empty());
    state.agent_title = title.map(label);
}

/// The agent's new option list. Without one, the pickers stay as they are.
fn offer_options(state: &mut AgentSnapshot, offered: &Value) -> Result<()> {
    if !offered.is_array() {
        return Err(Malformed("Agent options update has no options.").into());
    }
    replace_options(state, options::from_config_options(offered));
    Ok(())
}

/// Text from the agent. Only a reply or a new tool call ends its reasoning: agents also report
/// their commands, options and usage in the middle of it.
fn chunk(state: &mut AgentSnapshot, role: MessageRole, update: &Value) {
    state.message(role, &content_text(&update["content"]));
    if state.replaying {
        replay::untimed(state);
    }
}

/// An older-style mode change: mark it on the mode option that offers it.
fn current_mode(state: &mut AgentSnapshot, update: &Value) {
    let Some(mode) = update["currentModeId"].as_str() else {
        return;
    };
    for option in &mut state.config_options {
        if option.category.as_deref() == Some(MODE) && option.offers(mode) {
            option.current = mode.to_owned();
        }
    }
}

/// Take the agent's new option list, keeping an older-style model picker it doesn't repeat.
pub(super) fn replace_options(state: &mut AgentSnapshot, mut updated: Vec<options::ConfigOption>) {
    let has_model = updated.iter().any(options::ConfigOption::is_model);
    if !has_model
        && let Some(model) = state
            .config_options
            .iter()
            .find(|option| option.legacy_model)
            .cloned()
    {
        updated.insert(0, model);
    }
    state.config_options = updated;
}

pub(super) fn content_text(content: &Value) -> String {
    match content["type"].as_str() {
        Some("text") => content["text"].as_str().unwrap_or_default().into(),
        Some("resource_link") => format!(
            "[{}] {}",
            content["name"].as_str().unwrap_or(texts::resource()),
            content["uri"].as_str().unwrap_or_default()
        ),
        Some("resource") => resource_text(&content["resource"]),
        Some(kind) => texts::unsupported(kind),
        None => texts::malformed().into(),
    }
}

/// The text a resource brings, or else where it is.
fn resource_text(resource: &Value) -> String {
    if let Some(text) = resource["text"].as_str() {
        return text.into();
    }
    resource["uri"]
        .as_str()
        .map_or_else(|| texts::resource_unknown().to_owned(), texts::resource_at)
}

fn plan(state: &mut AgentSnapshot, update: &Value) -> Result<()> {
    let entries = update["entries"]
        .as_array()
        .ok_or(Malformed("Agent plan has no entries."))?;
    if entries.len() > MAX_PLAN_ENTRIES {
        return Err(Malformed("Agent plan has more steps than Orin keeps.").into());
    }
    // Each update carries the whole plan, so it replaces the last one instead of piling up.
    state.plan = entries
        .iter()
        .map(|entry| PlanEntry {
            content: label(entry["content"].as_str().unwrap_or_default()),
            status: label(entry["status"].as_str().unwrap_or("pending")),
        })
        .collect();
    Ok(())
}
