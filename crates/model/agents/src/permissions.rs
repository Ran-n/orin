// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 17:35:23.444418
//+ Revised: 	2026/11/26 06:19:33.836599
// -----------------------------------------------------------------------------

//! The approvals an agent asks for: which it may ask, what it offers, and the answer sent back.

use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::collections::HashSet;

use super::{
    AgentSnapshot, AgentStatus, PendingPermission, PermissionOption,
    limits::{id_fits, label},
    protocol, updates,
};

/// Limits on what an adapter may ask at once, so a faulty one can't grow the UI without bound.
pub(super) const MAX_PENDING_PERMISSIONS: usize = 32;
const MAX_PERMISSION_OPTIONS: usize = 64;

/// The kinds of answer ACP lets an agent offer.
const OPTION_KINDS: [&str; 4] = ["allow_once", "allow_always", "reject_once", "reject_always"];
const DEFAULT_TITLE: &str = "Agent operation requires permission";

pub(super) fn receive(state: &mut AgentSnapshot, id: &Value, params: &Value) -> Result<()> {
    let request_id = admit(state, id, params)?;
    let tool = &params["toolCall"];
    // Read before the call is recorded: a request that can't be shown leaves no call behind.
    let options = offered(&params["options"])?;
    let tool_call_id = text(
        tool,
        "toolCallId",
        "Permission request has no tool call id.",
    )?;
    record_call(state, tool, &tool_call_id)?;
    state.finish_thought();
    state.pending_permissions.push(PendingPermission {
        request_id,
        title: title(state, tool, &tool_call_id),
        tool_call_id,
        options,
    });
    state.status = AgentStatus::WaitingPermission;
    Ok(())
}

/// Record the call the request is about. One that doesn't fit leaves the calls as they were, since
/// nothing was asked about it.
fn record_call(state: &mut AgentSnapshot, tool: &Value, id: &str) -> Result<()> {
    let index = state.tool_calls.iter().position(|call| call.id == id);
    let earlier = index.map(|index| (index, state.tool_calls[index].clone()));
    let changed_files = state.changed_files.len();
    let recorded = updates::tool_update(state, tool);
    if recorded.is_err() {
        state.changed_files.truncate(changed_files);
        match earlier {
            Some((index, call)) => state.tool_calls[index] = call,
            None => state.tool_calls.retain(|call| call.id != id),
        }
    }
    recorded
}

/// What the request is about: its own title, or the one the call it belongs to was announced with
/// (a call with no title is recorded under its id, which says nothing).
fn title(state: &AgentSnapshot, tool: &Value, tool_call_id: &str) -> String {
    let announced = || {
        state
            .tool_calls
            .iter()
            .find(|call| call.id == tool_call_id && call.title != call.id)
            .map(|call| call.title.clone())
    };
    tool["title"]
        .as_str()
        .map(label)
        .or_else(announced)
        .unwrap_or_else(|| DEFAULT_TITLE.to_owned())
}

/// Whether the session can take this request now; its id as text when it can.
fn admit(state: &AgentSnapshot, id: &Value, params: &Value) -> Result<String> {
    ensure_may_ask(state, params)?;
    let request_id = serde_json::to_string(id)?;
    ensure!(
        id_fits(&request_id),
        "Agent supplied an overlong permission request id."
    );
    ensure!(
        !state
            .pending_permissions
            .iter()
            .any(|request| request.request_id == request_id),
        "Agent reused a pending permission request id."
    );
    Ok(request_id)
}

/// The request belongs to the live session, arrives during a turn, and fits the pending limit.
fn ensure_may_ask(state: &AgentSnapshot, params: &Value) -> Result<()> {
    ensure!(
        params["sessionId"].as_str() == state.session_id.as_deref(),
        "Permission request belongs to an unknown session."
    );
    ensure!(
        state.is_busy(),
        "Agent requested permission outside an active turn."
    );
    ensure!(
        state.pending_permissions.len() < MAX_PENDING_PERMISSIONS,
        "Agent has too many pending permission requests."
    );
    Ok(())
}

/// The answers the agent offers: at least one, not too many, each with its own id.
fn offered(options: &Value) -> Result<Vec<PermissionOption>> {
    let options = options
        .as_array()
        .context("Agent supplied no permission options.")?
        .iter()
        .map(option)
        .collect::<Result<Vec<_>>>()?;
    ensure!(!options.is_empty(), "Agent supplied no permission options.");
    ensure!(
        options.len() <= MAX_PERMISSION_OPTIONS,
        "Agent supplied too many permission options."
    );
    let unique: HashSet<_> = options.iter().map(|option| &option.option_id).collect();
    ensure!(
        unique.len() == options.len(),
        "Agent supplied duplicate permission option ids."
    );
    Ok(options)
}

fn option(value: &Value) -> Result<PermissionOption> {
    let kind = text(value, "kind", "Permission option has no kind.")?;
    ensure!(
        OPTION_KINDS.contains(&kind.as_str()),
        "Agent supplied an unsupported permission option kind."
    );
    let option = PermissionOption {
        option_id: text(value, "optionId", "Permission option has no id.")?,
        name: label(&text(value, "name", "Permission option has no name.")?),
        kind,
    };
    ensure!(
        !option.option_id.is_empty() && id_fits(&option.option_id),
        "Agent supplied an empty or overlong permission option id."
    );
    Ok(option)
}

fn text(value: &Value, field: &str, missing: &'static str) -> Result<String> {
    Ok(value[field].as_str().context(missing)?.into())
}

pub(super) fn answer(
    state: &mut AgentSnapshot,
    request_id: &str,
    selected: Option<&str>,
) -> Result<Value> {
    let index = pending_index(state, request_id)?;
    if let Some(option) = selected {
        ensure_offered(&state.pending_permissions[index], option)?;
    }
    let id = serde_json::from_str(&state.pending_permissions[index].request_id)?;
    state.pending_permissions.remove(index);
    if state.pending_permissions.is_empty() && state.status == AgentStatus::WaitingPermission {
        state.status = AgentStatus::Working;
    }
    Ok(protocol::permission_response(id, selected))
}

/// Whether the request `request_id` still waits for an answer.
pub(super) fn is_pending(state: &AgentSnapshot, request_id: &str) -> bool {
    pending_index(state, request_id).is_ok()
}

fn pending_index(state: &AgentSnapshot, request_id: &str) -> Result<usize> {
    state
        .pending_permissions
        .iter()
        .position(|request| request.request_id == request_id)
        .context("This permission request is no longer pending.")
}

pub(super) fn ensure_offered(request: &PendingPermission, option: &str) -> Result<()> {
    ensure!(
        request
            .options
            .iter()
            .any(|candidate| candidate.option_id == option),
        "This permission option was not offered by the agent."
    );
    Ok(())
}

pub(super) fn cancel_all(state: &mut AgentSnapshot) -> Result<Vec<Value>> {
    let ids: Vec<_> = state
        .pending_permissions
        .iter()
        .map(|request| request.request_id.clone())
        .collect();
    ids.iter().map(|id| answer(state, id, None)).collect()
}
