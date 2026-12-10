/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 00:31:43.228504
+ Revised: 	2026/12/10 00:31:43.228504
*/

//! What the developer accepts, the notices a session keeps, and the small questions a snapshot
//! answers about itself: whether anyone has spoken, and whether options can change now.

use super::idle_session;
use crate::{AgentSnapshot, AgentStatus, MessageRole, Provider, ToolDiff};
use std::path::{Path, PathBuf};

#[test]
fn unit_accepting_a_change_marks_only_a_file_the_agent_reported_once() {
    let (session, mut child) = idle_session();
    crate::state::lock(&session.state).changed_files = vec![PathBuf::from("a.rs")];
    session.mark_reviewed(Path::new("b.rs"));
    assert!(session.snapshot().reviewed_files.is_empty(), "not reported");
    session.mark_reviewed(Path::new("a.rs"));
    session.mark_reviewed(Path::new("a.rs"));
    assert_eq!(session.snapshot().reviewed_files, [PathBuf::from("a.rs")]);
    drop(session);
    child.wait().unwrap();
}

#[test]
fn unit_a_note_from_orin_is_a_notice_in_the_conversation() {
    let (session, mut child) = idle_session();
    session.note("Undid the edit to a.rs.");
    let snapshot = session.snapshot();
    let last = snapshot.messages.last().expect("the note is a message");
    assert_eq!(last.role, MessageRole::Notice);
    assert_eq!(last.text, "Undid the edit to a.rs.");
    drop(session);
    child.wait().unwrap();
}

#[test]
fn unit_only_the_users_own_message_counts_as_someone_having_spoken() {
    let mut state = AgentSnapshot::new(Provider::Claude);
    assert!(!state.has_spoken());
    state.user_message("", Vec::new());
    state.message(MessageRole::Agent, "hello");
    assert!(state.has_spoken());
    let mut agent_only = AgentSnapshot::new(Provider::Claude);
    agent_only.message(MessageRole::Agent, "unprompted");
    assert!(!agent_only.has_spoken());
}

#[test]
fn unit_options_can_change_only_between_turns() {
    let mut state = AgentSnapshot::new(Provider::Claude);
    for (status, expected) in [
        (AgentStatus::Ready, true),
        (AgentStatus::Working, false),
        (AgentStatus::Starting, false),
    ] {
        state.status = status;
        assert_eq!(state.takes_options(), expected, "{status:?}");
    }
}

#[test]
fn unit_an_empty_diff_holds_no_bytes_and_any_text_makes_it_not_empty() {
    assert!(ToolDiff::default().is_empty());
    let diff = ToolDiff {
        path: "a.rs".into(),
        ..ToolDiff::default()
    };
    assert!(!diff.is_empty());
    assert_eq!(diff.len(), "a.rs".len());
}
