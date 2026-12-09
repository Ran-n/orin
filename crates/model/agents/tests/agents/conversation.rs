/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 18:02:55.077310
+ Revised: 	2026/12/02 16:35:25.385294
*/

//! Whole turns through a real adapter process: the handshake, streaming, plans and tool calls.

use super::support::{ready, spawn, wait};
use orin_agents::{
    AgentMessage, AgentStatus, ImageAttachment, MessageRole, Prompt, fixture::STREAMED_LINES,
};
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
    let known = ready(&session);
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

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nimage";
const JPEG: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0, 1, 2];

#[test]
fn integration_images_reach_the_agent_as_image_blocks() {
    let directory = tempfile::tempdir().unwrap();
    let mut session = spawn("normal", directory.path());
    let state = ready(&session);
    assert!(state.prompt_images, "the fixture says it reads images");
    let images = vec![
        ImageAttachment::new("shot.png", PNG.to_vec()).unwrap(),
        ImageAttachment::new("photo.jpg", JPEG.to_vec()).unwrap(),
    ];
    session
        .send(Prompt {
            images,
            ..Prompt::text("What is this?")
        })
        .unwrap();
    let state = wait(&session, |state| {
        state.status == AgentStatus::Ready && state.messages.len() == 2
    });
    assert_eq!(
        state.messages[1].text,
        "Saw 2 images: image/png, image/jpeg."
    );
    let sent = &state.messages[0];
    assert_eq!(sent.role, MessageRole::User);
    let names: Vec<_> = sent
        .attachments
        .iter()
        .map(|image| image.name.as_str())
        .collect();
    assert_eq!(names, ["shot.png", "photo.jpg"]);
    let folder = stored_folder(sent, &[PNG, JPEG]);
    session.stop().unwrap();
    assert!(
        !folder.exists(),
        "a stopped session leaves no images behind"
    );
}

/// The folder `message`'s images wait in, once each is checked to hold `bytes` there and none
/// of them in memory.
fn stored_folder(message: &AgentMessage, bytes: &[&[u8]]) -> std::path::PathBuf {
    for (image, expected) in message.attachments.iter().zip(bytes) {
        assert!(image.data.is_empty(), "a sent image's bytes leave memory");
        let file = image
            .stored
            .as_deref()
            .expect("a sent image waits in a file");
        assert_eq!(std::fs::read(file).unwrap(), *expected);
    }
    let first = message.attachments[0].stored.as_deref().unwrap();
    first.parent().unwrap().to_path_buf()
}

#[test]
fn integration_an_agent_without_image_support_refuses_images() {
    let directory = tempfile::tempdir().unwrap();
    let mut session = spawn("no-images", directory.path());
    let state = ready(&session);
    assert!(!state.prompt_images);
    let image = ImageAttachment::new("shot.png", PNG.to_vec()).unwrap();
    let error = session
        .send(Prompt {
            images: vec![image],
            ..Prompt::text("What is this?")
        })
        .unwrap_err();
    assert_eq!(error.to_string(), "Claude Code doesn't take images.");
    assert!(session.snapshot().messages.is_empty(), "nothing was sent");
    session.stop().unwrap();
}
