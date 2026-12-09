/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 03:18:51.924694
+ Revised: 	2026/12/02 16:35:24.029818
*/

//! The handoff text: its order, its tool lines and image paths, and what it leaves out when the
//! conversation is too long.

use super::{PREFACE, UNKNOWN_WINDOW_BUDGET, budget, handoff_text};
use crate::{AgentMessage, AgentSnapshot, ImageAttachment, MessageRole, Provider, ToolCall};
use serde_json::json;
use std::{path::PathBuf, sync::Arc};

fn said(role: MessageRole, text: &str) -> Arc<AgentMessage> {
    Arc::new(AgentMessage::new(role, text))
}

fn call(kind: &str, title: &str, after_message: usize) -> Arc<ToolCall> {
    Arc::new(ToolCall {
        id: format!("{kind}-{after_message}"),
        title: title.into(),
        kind: kind.into(),
        status: "completed".into(),
        after_message,
        ..ToolCall::default()
    })
}

fn conversation() -> AgentSnapshot {
    let mut snapshot = AgentSnapshot::new(Provider::Claude);
    snapshot.messages = vec![
        said(MessageRole::User, "Fix the greeting"),
        said(MessageRole::Thought, "Thinking it over"),
        said(MessageRole::Agent, "I updated it."),
        said(MessageRole::Notice, "Signed in again."),
        said(MessageRole::User, "Now run the tests"),
        said(MessageRole::Agent, "They pass."),
    ];
    let mut edit = call("edit", "Edit main", 2);
    Arc::make_mut(&mut edit).locations = vec![PathBuf::from("src/main.rs")];
    let mut run = call("execute", "Terminal", 5);
    Arc::make_mut(&mut run).raw_input = Some(json!({"command": "cargo test"}));
    snapshot.tool_calls = vec![edit, run];
    snapshot
}

#[test]
fn unit_the_conversation_goes_oldest_first_with_a_line_per_tool_call() {
    let text = handoff_text(&conversation(), UNKNOWN_WINDOW_BUDGET);
    let expected = [
        PREFACE,
        "User: Fix the greeting",
        "Edited src/main.rs",
        "Assistant: I updated it.",
        "User: Now run the tests",
        "Ran cargo test",
        "Assistant: They pass.",
    ]
    .join("\n\n");
    assert_eq!(text, expected);
    assert!(!text.contains("Thinking it over"), "reasoning stays out");
    assert!(
        !text.contains("Signed in again"),
        "Orin's own notes stay out"
    );
}

#[test]
fn unit_each_kind_of_call_reads_as_what_it_did() {
    let mut snapshot = AgentSnapshot::new(Provider::Claude);
    snapshot.messages = vec![said(MessageRole::User, "Look around")];
    let mut read = call("read", "Read", 1);
    Arc::make_mut(&mut read).locations = vec![PathBuf::from("a.rs"), PathBuf::from("a.rs")];
    let mut listed = call("execute", "Run", 1);
    Arc::make_mut(&mut listed).raw_input = Some(json!({"command": ["git", "status"]}));
    snapshot.tool_calls = vec![
        read,
        listed,
        call("execute", "npm test", 1),
        call("search", "greeting", 1),
        call("fetch", "https://example.com", 1),
        call("think", "Planning", 1),
    ];
    let text = handoff_text(&snapshot, UNKNOWN_WINDOW_BUDGET);
    for line in [
        "Read a.rs\n",
        "Ran git status\n",
        "Ran npm test\n",
        "Searched: greeting\n",
        "Fetched https://example.com\n",
        "Used a tool: Planning",
    ] {
        assert!(text.contains(line), "{line:?} missing from {text}");
    }
}

#[test]
fn unit_images_go_as_their_file_paths() {
    let mut message = AgentMessage::new(MessageRole::User, "What is this?");
    let image = |name: &str, stored: Option<&str>| ImageAttachment {
        name: name.into(),
        mime: "image/png".into(),
        data: Arc::from(Vec::new()),
        size: 1,
        stored: stored.map(PathBuf::from),
    };
    message.attachments = vec![
        image("shot.png", Some("/tmp/orin-1/images/1/1.png")),
        image("Pasted image 1.png", None),
    ];
    let mut snapshot = AgentSnapshot::new(Provider::Claude);
    snapshot.messages = vec![Arc::new(message)];
    let text = handoff_text(&snapshot, UNKNOWN_WINDOW_BUDGET);
    assert!(
        text.ends_with(
            "User: What is this?\n(Image: /tmp/orin-1/images/1/1.png)\n(Image: Pasted image 1.png)"
        ),
        "{text}"
    );
}

#[test]
fn unit_too_long_drops_the_oldest_first_and_says_how_many() {
    let mut snapshot = AgentSnapshot::new(Provider::Claude);
    snapshot.messages = (0..10)
        .map(|turn| said(MessageRole::User, &format!("{turn} {}", "x".repeat(100))))
        .collect();
    let budget = PREFACE.len() + 3 * 110;
    let text = handoff_text(&snapshot, budget);
    assert!(text.contains("(7 earlier messages left out)"), "{text}");
    assert!(!text.contains("User: 6 "), "{text}");
    assert!(
        text.contains("User: 7 ") && text.contains("User: 9 "),
        "{text}"
    );
}

#[test]
fn unit_the_latest_user_message_is_kept_even_past_the_budget() {
    let mut snapshot = AgentSnapshot::new(Provider::Claude);
    snapshot.messages = vec![
        said(MessageRole::User, "early"),
        said(MessageRole::Agent, "answer"),
        said(MessageRole::User, &"long ".repeat(1_000)),
        said(MessageRole::Agent, "last answer"),
    ];
    let text = handoff_text(&snapshot, 10);
    assert!(text.contains("(2 earlier messages left out)"), "{text}");
    assert!(
        text.contains("User: long long"),
        "the latest user message stays"
    );
    assert!(
        text.ends_with("Assistant: last answer"),
        "what follows it stays"
    );
}

#[test]
fn unit_an_empty_conversation_is_the_preface_alone() {
    let text = handoff_text(&AgentSnapshot::new(Provider::Codex), UNKNOWN_WINDOW_BUDGET);
    assert_eq!(text, PREFACE);
}

#[test]
fn unit_the_budget_is_sixty_percent_of_the_window_or_a_fixed_size() {
    assert_eq!(budget(None), UNKNOWN_WINDOW_BUDGET);
    assert_eq!(budget(Some(0)), UNKNOWN_WINDOW_BUDGET);
    // 200 000 tokens of about 4 characters, 60 % of them.
    assert_eq!(budget(Some(200_000)), 480_000);
}
