/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 17:50:00.412454
+ Revised: 	2026/12/27 03:43:38.321138
*/

//! The session's state in memory, with no adapter: what each message from an agent does to it.

use super::{AgentSnapshot, AgentStatus, Provider, permissions, protocol, transport, updates};
use crate::state::{SharedState, lock};

use proptest::prelude::*;
use serde_json::{Value, json};
use std::{
    io::Cursor,
    sync::{Arc, Mutex},
};

mod activity;
mod commands;
mod engine_panic;
mod event_queue;
mod images;
mod languages;
mod late_updates;
mod plan_updates;
mod refusals;
mod replay;
mod review_and_state;
mod session_updates;
mod shutdown;
mod summary;
mod thought;
mod tool_limits;
mod transport_writes;
mod update_edges;
mod usage;
mod wire;

fn working() -> AgentSnapshot {
    let mut state = AgentSnapshot::new(Provider::Claude);
    state.status = AgentStatus::Working;
    state.session_id = Some("session".into());
    state
}

/// A process that runs for a minute unless it is ended.
pub(crate) fn sleeping_child() -> std::process::Child {
    #[cfg(windows)]
    let mut command = {
        let mut command = std::process::Command::new("ping");
        command.args(["-n", "60", "127.0.0.1"]);
        command
    };
    #[cfg(unix)]
    let mut command = {
        let mut command = std::process::Command::new("sleep");
        command.arg("60");
        command
    };
    command
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    orin_process::configure(&mut command);
    command.spawn().unwrap()
}

/// A session with no threads, whose process tree holds `child`: ending or dropping the session
/// ends the child, and the caller waits on it.
pub(crate) fn idle_session() -> (crate::AgentSession, std::process::Child) {
    let child = sleeping_child();
    let tree = std::sync::Arc::new(orin_process::ProcessTree::attach_child(&child).unwrap());
    let (events, _receiver) = std::sync::mpsc::sync_channel(1);
    let session = crate::AgentSession::unstarted(Provider::Claude, events, tree, child.id());
    (session, child)
}

fn permission(option: &str) -> Value {
    json!({"sessionId":"session","toolCall":{"toolCallId":"edit","title":"Edit the entrypoint"},
        "options":[{"optionId":option,"name":"Allow once","kind":"allow_once"}]})
}

#[test]
fn unit_permissions_reject_unknown_sessions_options_ids_and_kinds() {
    let mut state = working();
    let mut request = permission("allow");
    request["sessionId"] = json!("other");
    assert!(permissions::receive(&mut state, &json!(3), &request).is_err());
    let mut request = permission("allow");
    request["options"][0]["kind"] = json!("allow_everything");
    assert!(permissions::receive(&mut state, &json!(3), &request).is_err());
    permissions::receive(&mut state, &json!(3), &permission("allow")).unwrap();
    assert!(permissions::answer(&mut state, "3", Some("not-offered")).is_err());
    assert!(permissions::answer(&mut state, "999", Some("allow")).is_err());
    assert_eq!(state.pending_permissions.len(), 1);
    assert_eq!(
        permissions::cancel_all(&mut state).unwrap()[0]["result"]["outcome"],
        json!({"outcome":"cancelled"})
    );
    assert!(state.pending_permissions.is_empty());
}

#[test]
fn unit_duplicate_permission_option_ids_cannot_confuse_allow_and_reject() {
    let mut state = working();
    let mut request = permission("same-id");
    request["options"]
        .as_array_mut()
        .unwrap()
        .push(json!({"optionId":"same-id","kind":"reject_once","name":"Reject"}));
    assert!(permissions::receive(&mut state, &json!(1), &request).is_err());
    assert!(state.pending_permissions.is_empty());
}

#[test]
fn unit_a_permission_request_without_a_tool_call_id_is_refused() {
    let mut state = working();
    let mut request = permission("allow");
    request["toolCall"] = json!({"title":"Edit the entrypoint"});
    let refusal = permissions::receive(&mut state, &json!(4), &request).unwrap_err();
    assert!(
        refusal.to_string().contains("has no tool call id"),
        "{refusal}"
    );
    assert!(state.pending_permissions.is_empty());
}

#[test]
fn unit_a_poisoned_agent_state_is_recovered_and_the_failure_is_shown() {
    let state: SharedState = Arc::new(Mutex::new(AgentSnapshot::new(Provider::Claude)));
    let shared = state.clone();
    let panicking = std::thread::spawn(move || {
        let _held = shared.lock().unwrap();
        panic!("the engine panicked while holding the state");
    });
    assert!(panicking.join().is_err());
    let recovered = lock(&state);
    assert_eq!(recovered.status, AgentStatus::Failed);
    assert_eq!(
        recovered.error.as_deref(),
        Some("Agent state was interrupted. Start a new session.")
    );
    drop(recovered);
    // The recovery used to be repeated, and logged as an error, on every later lock.
    assert!(!state.is_poisoned());
}

#[test]
fn regression_a_request_without_a_title_shows_the_one_its_call_was_announced_with() {
    let mut state = working();
    let mut request = permission("allow");
    request["toolCall"] = json!({"toolCallId":"run"});
    permissions::receive(&mut state, &json!(1), &request).unwrap();
    assert_eq!(
        state.pending_permissions[0].title,
        "Agent operation requires permission"
    );
    updates::tool_update(
        &mut state,
        &json!({"toolCallId":"run","title":"Run rm -rf build"}),
    )
    .unwrap();
    permissions::receive(&mut state, &json!(2), &request).unwrap();
    assert_eq!(state.pending_permissions[1].title, "Run rm -rf build");
}

#[test]
fn unit_an_overlong_permission_option_id_is_refused_and_a_long_name_is_cut() {
    let mut state = working();
    let refused = permissions::receive(&mut state, &json!(1), &permission(&"x".repeat(2_000)));
    assert!(refused.is_err());
    let mut request = permission("allow");
    request["options"][0]["name"] = json!("n".repeat(5_000));
    permissions::receive(&mut state, &json!(2), &request).unwrap();
    assert!(state.pending_permissions[0].options[0].name.len() < 5_000);
}

#[test]
fn regression_calls_left_open_are_stopped_however_the_turn_ends() {
    // They used to look running forever: an amber dot, and ● in Mission control's tiles.
    let mut state = working();
    for (id, status) in [
        ("a", "pending"),
        ("b", "in_progress"),
        ("c", "completed"),
        ("d", "failed"),
    ] {
        updates::tool_update(&mut state, &json!({"toolCallId":id,"status":status})).unwrap();
    }
    let mut failed = state.clone();
    state.end_turn();
    let statuses: Vec<_> = state.tool_calls.iter().map(|call| &call.status).collect();
    assert_eq!(statuses, ["cancelled", "cancelled", "completed", "failed"]);
    failed.fail("The adapter exited.".into());
    assert_eq!(failed.tool_calls[0].status, "cancelled");
    // Work that outlives its turn still reports its result.
    updates::tool_update(&mut state, &json!({"toolCallId":"a","status":"completed"})).unwrap();
    assert_eq!(state.tool_calls[0].status, "completed");
}
