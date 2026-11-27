// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 17:07:37.024466
//+ Revised: 	2026/11/26 21:06:02.684195
// -----------------------------------------------------------------------------

//! Approvals through a real adapter process: given, refused, and cancelled with their turn.

use super::support::{ready, spawn, wait};
use orin_agents::AgentStatus;
use serde_json::Value;
use std::fs;

#[test]
fn integration_permission_is_explicit_and_tracks_a_real_file_change() {
    let directory = tempfile::tempdir().unwrap();
    let mut session = spawn("permission", directory.path());
    ready(&session);
    session.prompt("Update the entrypoint.").unwrap();
    let pending = wait(&session, |state| {
        state.status == AgentStatus::WaitingPermission
    });
    assert!(!directory.path().join("src/main.rs").exists());
    let permission = &pending.pending_permissions[0];
    assert_eq!(permission.options[0].kind, "allow_once");
    assert!(
        session
            .respond_permission(&permission.request_id, Some("unoffered-option"))
            .is_err()
    );
    assert_eq!(session.snapshot().pending_permissions.len(), 1);
    session
        .respond_permission(&permission.request_id, Some("allow-once"))
        .unwrap();
    let state = wait(&session, |state| {
        state.status == AgentStatus::Ready && state.stop_reason.is_some()
    });
    assert_eq!(state.tool_calls[0].status, "completed");
    assert!(
        state
            .changed_files
            .iter()
            .any(|path| path.ends_with("src/main.rs"))
    );
    assert!(
        fs::read_to_string(directory.path().join("src/main.rs"))
            .unwrap()
            .contains("Created with Orin")
    );
    assert!(state.pending_permissions.is_empty());
    session.stop().unwrap();
}

#[test]
fn integration_rejected_permission_never_writes_the_file() {
    let directory = tempfile::tempdir().unwrap();
    let mut session = spawn("permission", directory.path());
    ready(&session);
    session.prompt("Reject this change.").unwrap();
    let pending = wait(&session, |state| !state.pending_permissions.is_empty());
    session
        .respond_permission(
            &pending.pending_permissions[0].request_id,
            Some("reject-once"),
        )
        .unwrap();
    let state = wait(&session, |state| {
        state.status == AgentStatus::Ready && state.stop_reason.is_some()
    });
    assert!(!directory.path().join("src/main.rs").exists());
    assert!(state.changed_files.is_empty());
    assert!(
        state
            .messages
            .iter()
            .any(|message| message.text.contains("Change rejected."))
    );
    session.stop().unwrap();
}

#[test]
fn integration_cancel_answers_pending_permissions_before_cancelling_the_turn() {
    let directory = tempfile::tempdir().unwrap();
    let mut session = spawn("permission", directory.path());
    ready(&session);
    session.prompt("Cancel this change.").unwrap();
    wait(&session, |state| !state.pending_permissions.is_empty());
    session.cancel().unwrap();
    let state = wait(&session, |state| {
        state.status == AgentStatus::Ready && state.stop_reason.as_deref() == Some("cancelled")
    });
    assert!(state.pending_permissions.is_empty());
    assert!(
        state.tool_calls.iter().all(|call| call.status != "pending"),
        "a cancelled call is not left waiting: {:?}",
        state.tool_calls
    );
    assert!(!directory.path().join("src/main.rs").exists());
    let frames: Vec<Value> = fs::read_to_string(directory.path().join("wire.jsonl"))
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let response = frames
        .iter()
        .position(|frame| frame["result"]["outcome"]["outcome"] == "cancelled")
        .unwrap();
    let cancel = frames
        .iter()
        .position(|frame| frame["method"] == "session/cancel")
        .unwrap();
    assert!(response < cancel);
    session.stop().unwrap();
}

#[test]
fn regression_a_permission_answered_twice_at_once_shows_no_error() {
    // A double press queued two answers; the second found the request gone and said so.
    let directory = tempfile::tempdir().unwrap();
    let mut session = spawn("permission", directory.path());
    ready(&session);
    session.prompt("Update the entrypoint.").unwrap();
    let pending = wait(&session, |state| !state.pending_permissions.is_empty());
    let request = &pending.pending_permissions[0].request_id;
    session
        .respond_permission(request, Some("allow-once"))
        .unwrap();
    // The first answer may already have gone: then the second is refused at once, not queued.
    if let Err(error) = session.respond_permission(request, Some("allow-once")) {
        assert_eq!(error.to_string(), "This permission is no longer pending.");
    }
    let state = wait(&session, |state| {
        state.status == AgentStatus::Ready && state.stop_reason.is_some()
    });
    assert_eq!(state.error, None);
    session.stop().unwrap();
}
