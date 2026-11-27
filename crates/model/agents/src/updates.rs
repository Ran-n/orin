// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 17:35:21.803720
//+ Revised: 	2026/11/27 00:32:27.531596
// -----------------------------------------------------------------------------

//! `session/update` notifications: what the agent says, does, plans and offers.

mod tools;

pub(super) use tools::tool_update;
#[cfg(test)]
pub(super) use tools::{MAX_CHANGED_FILES, MAX_TOOL_PATHS};

use anyhow::Result;
use serde_json::Value;

use super::{
    AgentSnapshot, MessageRole, PlanEntry, limits::label, options, state::MAX_PLAN_ENTRIES,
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
        "agent_message_chunk" => chunk(state, MessageRole::Agent, update)?,
        "agent_thought_chunk" => chunk(state, MessageRole::Thought, update)?,
        "user_message_chunk" => {} // Orin already recorded the user's outgoing text.
        "tool_call" | "tool_call_update" => tool_update(state, update)?,
        "plan" => plan(state, update)?,
        "config_option_update" => offer_options(state, &update["configOptions"])?,
        "current_mode_update" => current_mode(state, update),
        _ => tracing::debug!("received an optional ACP update outside the supported baseline"),
    }
    Ok(())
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
fn chunk(state: &mut AgentSnapshot, role: MessageRole, update: &Value) -> Result<()> {
    state.message(role, &content_text(&update["content"]))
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
    let has_model = updated
        .iter()
        .any(|option| option.category.as_deref() == Some("model"));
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
            content["name"].as_str().unwrap_or("Resource"),
            content["uri"].as_str().unwrap_or_default()
        ),
        Some("resource") => content["resource"]["text"]
            .as_str()
            .map(String::from)
            .unwrap_or_else(|| {
                format!(
                    "[Resource: {}]",
                    content["resource"]["uri"].as_str().unwrap_or("unknown")
                )
            }),
        Some(kind) => format!("[Unsupported {kind} content]"),
        None => "[Malformed agent content]".into(),
    }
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
    state.ensure_text_fits("")
}
