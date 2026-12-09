/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:49:27.431120
+ Revised: 	2026/12/02 16:35:25.444416
*/

//! Closing a session and opening it again through a real adapter process: a load brings its
//! messages back, a resume says the conversation isn't shown, an id the agent no longer has fails
//! with its reason, and an agent that offers neither can't be reopened.

use super::support::{ready, wait};
use orin_agents::{
    AgentSession, AgentSnapshot, AgentStatus, MessageRole, Provider, Reopen, Start,
    fixture::REPLAYED,
};
use std::process::Command;

fn fixture(mode: &str, directory: &std::path::Path, start: Start) -> AgentSession {
    let mut command = Command::new(env!("CARGO_BIN_EXE_orin-acp-fixture"));
    command.env("ORIN_ACP_FIXTURE_MODE", mode);
    AgentSession::reopen_command(Provider::Claude, command, directory, start).unwrap()
}

/// A session in `mode`, closed once it has said hello: what it announced and its id.
fn closed(mode: &str, directory: &std::path::Path) -> (Reopen, String) {
    let mut session = fixture(mode, directory, Start::New);
    let state = ready(&session);
    session.stop().unwrap();
    (state.reopen, state.session_id.unwrap())
}

fn texts(state: &AgentSnapshot) -> Vec<(MessageRole, &str)> {
    state
        .messages
        .iter()
        .map(|message| (message.role, message.text.as_str()))
        .collect()
}

#[test]
fn integration_a_loaded_session_shows_its_four_messages_and_takes_new_ones() {
    let directory = tempfile::tempdir().unwrap();
    let (reopen, id) = closed("normal", directory.path());
    assert_eq!(reopen, Reopen::Load);
    let start = Start::again(reopen, id.clone()).unwrap();
    let mut session = fixture("normal", directory.path(), start);
    let state = ready(&session);
    let mut expected = Vec::new();
    for (asked, answered) in REPLAYED {
        expected.push((MessageRole::User, asked));
        expected.push((MessageRole::Agent, answered));
    }
    assert_eq!(texts(&state), expected);
    assert!(!state.replaying && state.error.is_none());
    assert_eq!(state.session_id.as_deref(), Some(id.as_str()));
    session.prompt("and now?").unwrap();
    let state = wait(&session, |state| {
        state.status == AgentStatus::Ready && state.messages.len() > 4 + 2
    });
    assert_eq!(
        state.messages[4].text, "and now?",
        "the user's live text isn't doubled"
    );
    assert_eq!(
        state
            .messages
            .iter()
            .filter(|m| m.role == MessageRole::User)
            .count(),
        3
    );
    session.stop().unwrap();
}

#[test]
fn integration_a_resumed_session_starts_with_the_notice() {
    let directory = tempfile::tempdir().unwrap();
    let (reopen, id) = closed("resume-only", directory.path());
    assert_eq!(reopen, Reopen::Resume);
    let mut session = fixture(
        "resume-only",
        directory.path(),
        Start::again(reopen, id).unwrap(),
    );
    let state = ready(&session);
    assert_eq!(
        texts(&state),
        [(
            MessageRole::Notice,
            "Continued from an earlier session; its messages aren't shown here"
        )]
    );
    session.stop().unwrap();
}

#[test]
fn integration_a_session_the_agent_no_longer_has_fails_with_its_reason() {
    let directory = tempfile::tempdir().unwrap();
    for start in [Start::Load("gone".into()), Start::Resume("gone".into())] {
        let mode = if matches!(start, Start::Load(_)) {
            "normal"
        } else {
            "resume-only"
        };
        let mut session = fixture(mode, directory.path(), start);
        let state = wait(&session, |state| state.status == AgentStatus::Failed);
        assert_eq!(
            state.error.as_deref(),
            Some("Couldn't reopen this session: the agent no longer has it.")
        );
        session.stop().unwrap();
    }
}

#[test]
fn integration_an_agent_offering_neither_cant_be_reopened() {
    let directory = tempfile::tempdir().unwrap();
    let (reopen, id) = closed("no-load", directory.path());
    assert_eq!(reopen, Reopen::None);
    assert_eq!(Start::again(reopen, id), None);
    // Asked anyway (it stopped offering it since), the start fails and says why.
    let mut session = fixture(
        "no-load",
        directory.path(),
        Start::Load("fixture-session".into()),
    );
    let state = wait(&session, |state| state.status == AgentStatus::Failed);
    assert!(
        state
            .error
            .unwrap()
            .starts_with("Couldn't reopen this session: ")
    );
    session.stop().unwrap();
}
