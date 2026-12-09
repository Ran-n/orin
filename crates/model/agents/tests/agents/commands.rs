// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 05:41:49.878162
//+ Revised: 	2026/11/30 05:41:49.878162
// -----------------------------------------------------------------------------

//! The agent's slash commands through a real adapter process: offered once the session exists,
//! and run by sending their text as an ordinary message.

use super::support::{ready, spawn, wait};
use orin_agents::{AgentStatus, MessageRole};
use serde_json::Value;
use std::fs;

#[test]
fn integration_the_adapter_offers_its_commands_after_start() {
    let directory = tempfile::tempdir().unwrap();
    let mut session = spawn("normal", directory.path());
    let state = wait(&session, |state| !state.commands.is_empty());
    let names: Vec<&str> = state
        .commands
        .iter()
        .map(|command| command.name.as_str())
        .collect();
    assert_eq!(names, ["review", "plan", "web"]);
    assert_eq!(state.commands[2].hint.as_deref(), Some("query"));
    session.stop().unwrap();
}

#[test]
fn integration_a_command_is_sent_as_one_text_block_and_runs() {
    let directory = tempfile::tempdir().unwrap();
    let mut session = spawn("normal", directory.path());
    ready(&session);
    session.prompt("/review").unwrap();
    let state = wait(&session, |state| {
        state.status == AgentStatus::Ready && state.messages.len() >= 2
    });
    assert_eq!(state.messages[0].role, MessageRole::User);
    assert_eq!(
        state.messages[0].text, "/review",
        "shown as the user's message"
    );
    assert_eq!(state.messages[1].text, "Ran /review");
    let prompt = fs::read_to_string(directory.path().join("wire.jsonl"))
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .find(|frame| frame["method"] == "session/prompt")
        .unwrap();
    assert_eq!(
        prompt["params"]["prompt"],
        serde_json::json!([{"type":"text","text":"/review"}])
    );
    session.stop().unwrap();
}

#[test]
fn integration_an_adapter_without_commands_offers_none() {
    let directory = tempfile::tempdir().unwrap();
    let mut session = spawn("no-commands", directory.path());
    let state = ready(&session);
    // The prompt's reply comes after anything sent at start, so nothing was offered.
    session.prompt("/review").unwrap();
    wait(&session, |state| {
        state.status == AgentStatus::Ready && state.messages.len() >= 2
    });
    assert!(state.commands.is_empty() && session.snapshot().commands.is_empty());
    session.stop().unwrap();
}
