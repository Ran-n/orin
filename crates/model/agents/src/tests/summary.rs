/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 14:19:29.345102
+ Revised: 	2026/12/02 16:35:25.086810
*/

//! Grouping sessions, their task titles, and the line about what each is doing.

use crate::{
    AgentGroup, AgentMessage, AgentSnapshot, AgentStatus, MessageRole, PendingPermission, Provider,
    ToolCall,
};
use std::path::PathBuf;

fn snapshot(status: AgentStatus) -> AgentSnapshot {
    let mut state = AgentSnapshot::new(Provider::Claude);
    state.status = status;
    state
}

fn said(state: &mut AgentSnapshot, role: MessageRole, text: &str) {
    state.messages.push(AgentMessage::new(role, text).into());
}

#[test]
fn unit_every_status_has_its_group() {
    use AgentStatus::*;
    for (status, group) in [
        (WaitingPermission, AgentGroup::NeedsYou),
        (AuthRequired, AgentGroup::NeedsYou),
        (Failed, AgentGroup::NeedsYou),
        (Starting, AgentGroup::Working),
        (Working, AgentGroup::Working),
        (Cancelling, AgentGroup::Working),
        (Ready, AgentGroup::Ready),
        (Stopped, AgentGroup::Ready),
    ] {
        assert_eq!(status.group(), group, "{status:?}");
    }
    assert_eq!(
        AgentGroup::ALL.map(AgentGroup::title),
        ["Needs you", "Working", "Ready"]
    );
}

#[test]
fn unit_the_task_title_is_the_first_line_of_the_first_request() {
    let mut state = snapshot(AgentStatus::Ready);
    assert_eq!(state.task_title(), None);
    said(&mut state, MessageRole::Agent, "Hello");
    assert_eq!(
        state.task_title(),
        None,
        "only the developer's words name the task"
    );
    said(
        &mut state,
        MessageRole::User,
        "\n  Fix the login bug\nand add a test",
    );
    said(&mut state, MessageRole::User, "Something else");
    assert_eq!(state.task_title().as_deref(), Some("Fix the login bug"));
}

#[test]
fn unit_a_long_title_is_cut_at_sixty_characters_without_splitting_one() {
    let mut state = snapshot(AgentStatus::Ready);
    // 59 single-byte characters, then multibyte ones across the cut.
    let text = format!("{}ñññññ", "a".repeat(57));
    said(&mut state, MessageRole::User, &text);
    let title = state.task_title().unwrap();
    assert_eq!(title.chars().count(), 60);
    assert_eq!(title, format!("{}ññ…", "a".repeat(57)));
    let exact = "b".repeat(60);
    let mut state = snapshot(AgentStatus::Ready);
    said(&mut state, MessageRole::User, &exact);
    assert_eq!(
        state.task_title(),
        Some(exact),
        "sixty characters fit whole"
    );
}

#[test]
fn unit_waiting_failing_and_starting_sessions_say_what_they_need() {
    let mut state = snapshot(AgentStatus::WaitingPermission);
    assert_eq!(state.summary(), "Asks for permission");
    state.pending_permissions.push(PendingPermission {
        request_id: "1".into(),
        title: "Edit src/main.rs\nmore".into(),
        tool_call_id: "t".into(),
        options: Vec::new(),
    });
    assert_eq!(state.summary(), "Asks: Edit src/main.rs");
    assert_eq!(
        snapshot(AgentStatus::AuthRequired).summary(),
        "Sign-in needed"
    );
    let mut failed = snapshot(AgentStatus::Failed);
    assert_eq!(failed.summary(), "Stopped");
    failed.error = Some("Adapter exited\nwith code 1".into());
    assert_eq!(failed.summary(), "Stopped: Adapter exited");
    assert_eq!(snapshot(AgentStatus::Starting).summary(), "Starting…");
    let mut reopening = snapshot(AgentStatus::Starting);
    reopening.session_id = Some("earlier".into());
    assert_eq!(
        reopening.summary(),
        "Reopening…",
        "an earlier session starting again"
    );
}

#[test]
fn unit_a_working_session_names_its_newest_step_and_its_files() {
    for status in [AgentStatus::Working, AgentStatus::Cancelling] {
        let mut state = snapshot(status);
        assert_eq!(state.summary(), "Thinking…");
        for title in ["Read src/lib.rs", "Run cargo test"] {
            state.tool_calls.push(
                ToolCall {
                    title: title.into(),
                    ..ToolCall::default()
                }
                .into(),
            );
        }
        assert_eq!(state.summary(), "Run cargo test");
        state.changed_files = vec![PathBuf::from("a.rs")];
        assert_eq!(state.summary(), "Run cargo test · 1 file");
        state.changed_files.push(PathBuf::from("b.rs"));
        assert_eq!(state.summary(), "Run cargo test · 2 files");
    }
}

#[test]
fn regression_a_new_turn_is_thinking_until_its_own_first_call() {
    // It used to name the last call of the turn before.
    let mut state = snapshot(AgentStatus::Working);
    let call = |after_message| ToolCall {
        title: "Run cargo test".into(),
        after_message,
        ..ToolCall::default()
    };
    said(&mut state, MessageRole::User, "Test it");
    state.tool_calls.push(call(1).into());
    said(&mut state, MessageRole::Agent, "It passes.");
    said(&mut state, MessageRole::User, "Now document it");
    assert_eq!(state.summary(), "Thinking…");
    state.tool_calls.push(call(3).into());
    assert_eq!(state.summary(), "Run cargo test");
}

#[test]
fn unit_a_turn_started_when_its_message_was_sent() {
    let mut state = snapshot(AgentStatus::Working);
    assert_eq!(state.turn_started(), None);
    state.message(MessageRole::User, "First");
    let first = state.turn_started().unwrap();
    state.message(MessageRole::Agent, "Done");
    assert_eq!(state.turn_started(), Some(first));
    state.message(MessageRole::User, "Second");
    assert!(state.turn_started().unwrap() >= first);
}

#[test]
fn unit_a_finished_session_counts_its_files_to_review() {
    for status in [AgentStatus::Ready, AgentStatus::Stopped] {
        let mut state = snapshot(status);
        assert_eq!(state.summary(), "Waiting for your intention");
        state.changed_files = vec![
            PathBuf::from("a.rs"),
            PathBuf::from("b.rs"),
            PathBuf::from("c.rs"),
        ];
        assert_eq!(state.summary(), "3 files to review");
    }
}

#[test]
fn regression_a_long_failure_or_permission_title_is_cut_in_the_summary() {
    let long = "y".repeat(100_000);
    let mut failed = snapshot(AgentStatus::Failed);
    failed.error = Some(long.clone());
    assert!(failed.summary().chars().count() <= crate::summary::SUMMARY_LIMIT + 10);
}
