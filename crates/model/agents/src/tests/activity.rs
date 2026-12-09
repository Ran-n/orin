// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 17:28:11.935937
//+ Revised: 	2026/11/29 18:34:13.793057
// -----------------------------------------------------------------------------

//! The lines a tile shows of what an agent did last.

use crate::{
    ActivityLine, AgentMessage, AgentSnapshot, CallState, MessageRole, Provider, ToolCall,
};

fn said(state: &mut AgentSnapshot, role: MessageRole, text: &str) {
    state.messages.push(AgentMessage::new(role, text).into());
}

fn ran(state: &mut AgentSnapshot, title: &str, status: &str) {
    state.tool_calls.push(
        ToolCall {
            id: title.into(),
            title: title.into(),
            status: status.into(),
            after_message: state.messages.len(),
            ..ToolCall::default()
        }
        .into(),
    );
}

/// A tool call that completed or failed.
fn finished(title: &str) -> ActivityLine {
    ActivityLine::Tool {
        title: title.into(),
        state: CallState::Done,
    }
}

/// A tool call still running.
fn running(title: &str) -> ActivityLine {
    ActivityLine::Tool {
        title: title.into(),
        state: CallState::Running,
    }
}

#[test]
fn regression_a_call_its_turn_left_unfinished_is_not_running() {
    let mut state = AgentSnapshot::new(Provider::Claude);
    ran(&mut state, "Run tests", "cancelled");
    assert_eq!(
        state.recent_activity(4),
        [ActivityLine::Tool {
            title: "Run tests".into(),
            state: CallState::Stopped
        }]
    );
}

#[test]
fn unit_tool_calls_alone_keep_their_order_and_state() {
    let mut state = AgentSnapshot::new(Provider::Claude);
    ran(&mut state, "Read a.rs", "completed");
    ran(&mut state, "Edit a.rs", "failed");
    ran(&mut state, "Run tests", "in_progress");
    assert_eq!(
        state.recent_activity(4),
        [
            finished("Read a.rs"),
            finished("Edit a.rs"),
            running("Run tests")
        ]
    );
}

#[test]
fn unit_replies_alone_show_their_first_line_and_skip_the_user() {
    let mut state = AgentSnapshot::new(Provider::Claude);
    said(&mut state, MessageRole::User, "Fix it");
    said(
        &mut state,
        MessageRole::Agent,
        "\n  Looking at the code.  \nMore detail",
    );
    said(&mut state, MessageRole::Thought, "thinking");
    said(&mut state, MessageRole::Agent, "   ");
    assert_eq!(
        state.recent_activity(4),
        [ActivityLine::Reply("Looking at the code.".into())]
    );
}

#[test]
fn unit_mixed_activity_is_in_the_order_it_happened_and_keeps_the_newest() {
    let mut state = AgentSnapshot::new(Provider::Claude);
    said(&mut state, MessageRole::User, "Fix it");
    said(&mut state, MessageRole::Agent, "First I read.");
    ran(&mut state, "Read a.rs", "completed");
    ran(&mut state, "Read b.rs", "completed");
    said(&mut state, MessageRole::Agent, "Now I edit.");
    ran(&mut state, "Edit a.rs", "pending");
    assert_eq!(
        state.recent_activity(4),
        [
            finished("Read a.rs"),
            finished("Read b.rs"),
            ActivityLine::Reply("Now I edit.".into()),
            running("Edit a.rs"),
        ]
    );
    assert_eq!(state.recent_activity(0), []);
}

#[test]
fn regression_a_reply_line_of_megabytes_is_cut_for_the_tile() {
    // A minified line as the first of a reply reached the tile whole, laid out on every frame.
    let mut state = AgentSnapshot::new(Provider::Claude);
    said(&mut state, MessageRole::Agent, &"x".repeat(1_000_000));
    let shown = state.recent_activity(4);
    let [ActivityLine::Reply(line)] = shown.as_slice() else {
        panic!("one reply line");
    };
    assert!(
        line.chars().count() <= crate::activity::LINE_LIMIT,
        "{}",
        line.len()
    );
    assert!(line.ends_with('…'));
}
