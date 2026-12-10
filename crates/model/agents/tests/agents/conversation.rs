/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 18:02:55.077310
+ Revised: 	2026/12/10 11:03:08.178307
*/

//! Whole turns through a real adapter process: the handshake, streaming, plans and tool calls.

use super::support::{ready, spawn, wait};
use orin_agents::{AgentStatus, MessageRole, fixture::STREAMED_LINES};
use serde_json::Value;
use std::fs;
#[test]
fn integration_handshake_streaming_and_wire_contract_are_real_subprocess_io() {
    let directory = tempfile::tempdir().unwrap();
    let mut session = spawn("normal", directory.path());
    ready(&session);
    session
        .prompt("Explain this project. 智慧\nDo not lose Unicode.")
        .unwrap();
    let state = wait(&session, |state| {
        state.status == AgentStatus::Ready && !state.messages.is_empty()
    });
    assert_eq!(state.messages[0].role, MessageRole::User);
    assert!(state.messages[0].text.contains("智慧\n"));
    assert!(
        state
            .messages
            .iter()
            .any(|message| message.role == MessageRole::Thought)
    );
    assert!(
        state
            .messages
            .iter()
            .any(|message| message.text == "I can update src/main.rs.")
    );
    let frames: Vec<Value> = fs::read_to_string(directory.path().join("wire.jsonl"))
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let mut golden: Value =
        serde_json::from_str(include_str!("golden/initialize-v1.json")).unwrap();
    golden["params"]["clientInfo"]["version"] = serde_json::json!(env!("CARGO_PKG_VERSION"));
    assert_eq!(frames[0], golden);
    assert_eq!(frames[1]["method"], "session/new");
    assert_eq!(frames[1]["params"]["mcpServers"], serde_json::json!([]));
    assert_eq!(frames[2]["method"], "session/prompt");
    assert_eq!(frames[2]["params"]["sessionId"], "fixture-session");
    session.stop().unwrap();
}

#[test]
fn integration_a_report_keeps_its_plan_and_shows_tool_calls_where_they_happened() {
    let directory = tempfile::tempdir().unwrap();
    let mut session = spawn("normal", directory.path());
    ready(&session);
    session.prompt("Report your progress.").unwrap();
    let state = wait(&session, |state| {
        state.status == AgentStatus::Ready && state.stop_reason.is_some()
    });
    // The malformed update in the middle of the turn was skipped, not fatal.
    assert!(state.error.is_none(), "{:?}", state.error);
    // The latest plan replaced the first; it is not conversation text.
    let plan: Vec<_> = state
        .plan
        .iter()
        .map(|entry| (entry.content.as_str(), entry.status.as_str()))
        .collect();
    assert_eq!(
        plan,
        [
            ("Read the entry point", "completed"),
            ("Update the greeting", "in_progress"),
            ("Run the tests", "pending"),
        ]
    );
    // You, the text before the tool call, then the text after it as its own message.
    let roles: Vec<_> = state.messages.iter().map(|message| message.role).collect();
    assert_eq!(
        roles,
        [MessageRole::User, MessageRole::Agent, MessageRole::Agent]
    );
    assert_eq!(state.messages[1].text, "Reading the entry point.");
    assert!(state.messages[2].text.starts_with("## Summary"));
    assert_eq!(state.tool_calls.len(), 1);
    assert_eq!(state.tool_calls[0].title, "Read src/main.rs");
    assert_eq!(state.tool_calls[0].after_message, 2);
    assert!(
        state.changed_files.is_empty(),
        "reading a file changes nothing"
    );
    session.stop().unwrap();
}

#[test]
fn integration_a_snapshot_is_copied_only_when_the_session_changed() {
    let directory = tempfile::tempdir().unwrap();
    let mut session = spawn("normal", directory.path());
    // The adapter offers its commands after the session opens, as real ones do: until they are
    // in, a ready session can still change.
    let known = wait(&session, |state| {
        state.status == AgentStatus::Ready && !state.commands.is_empty()
    });
    assert!(
        session.changed_snapshot(&known).is_none(),
        "an idle session has nothing new to copy"
    );
    session.prompt("Explain this project.").unwrap();
    let finished = wait(&session, |state| {
        state.status == AgentStatus::Ready && state.stop_reason.is_some()
    });
    assert_eq!(session.changed_snapshot(&known), Some(finished.clone()));
    assert!(session.changed_snapshot(&finished).is_none());
    session.stop().unwrap();
}

#[test]
fn integration_a_long_reply_streams_every_line_into_one_message() {
    // Given a fixture that streams its reply one line per frame
    let directory = tempfile::tempdir().unwrap();
    let mut session = spawn("stream-lines", directory.path());
    ready(&session);
    // When a prompt asks for the reply
    session.prompt("Stream the report.").unwrap();
    let state = wait(&session, |state| {
        state.status == AgentStatus::Ready && state.stop_reason.is_some()
    });
    // Then the turn ends cleanly, with every line in a single agent message
    assert!(state.error.is_none(), "{:?}", state.error);
    let replies: Vec<_> = state
        .messages
        .iter()
        .filter(|message| message.role == MessageRole::Agent)
        .collect();
    assert_eq!(replies.len(), 1);
    assert_eq!(replies[0].text.lines().count(), STREAMED_LINES);
    assert!(
        replies[0]
            .text
            .ends_with(&format!("line {STREAMED_LINES}\n"))
    );
    session.stop().unwrap();
}
