/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 18:02:55.217337
+ Revised: 	2026/12/02 18:01:30.642776
*/

//! Starting, signing in, running side by side, and stopping.

use super::support::{self, ready, spawn, wait};
use orin_agents::{AgentSession, AgentStatus, MessageRole, Provider};
use orin_process::launch::{Discovery, tool_path};
use std::{
    fs,
    process::Command,
    thread,
    time::{Duration, Instant},
};

/// Far longer than being told of an exit takes, and far shorter than any wait in the engine, so a
/// loaded machine doesn't fail what isn't on a timer.
const PROMPT: Duration = Duration::from_secs(1);
/// Longer than stopping takes on a loaded machine, and shorter than the join limit.

#[test]
fn integration_authentication_failure_and_explicit_recovery_are_structured() {
    let directory = tempfile::tempdir().unwrap();
    let mut session = spawn("auth", directory.path());
    let state = wait(&session, |state| state.status == AgentStatus::AuthRequired);
    assert!(state.error.unwrap().contains("Sign in"));
    assert_eq!(state.auth_methods[0].id, "fixture-login");
    assert!(session.authenticate("not-offered").is_err());
    session.authenticate("fixture-login").unwrap();
    assert_eq!(
        session.snapshot().error,
        None,
        "the request to sign in is being answered"
    );
    let state = ready(&session);
    assert!(state.messages.is_empty(), "nothing was forgotten");
    session.stop().unwrap();
}

#[test]
fn regression_signing_in_again_says_the_agent_forgot_the_conversation() {
    let directory = tempfile::tempdir().unwrap();
    let mut session = spawn("expired", directory.path());
    ready(&session);
    session.prompt("Remember the number 7.").unwrap();
    let state = wait(&session, |state| state.status == AgentStatus::AuthRequired);
    assert_eq!(
        state.tool_calls[0].status, "cancelled",
        "the turn is over, so its open call is too"
    );
    assert!(state.pending_permissions.is_empty());
    session.authenticate("fixture-login").unwrap();
    let state = ready(&session);
    let notice = state.messages.last().unwrap();
    assert_eq!(notice.role, MessageRole::Notice);
    assert!(notice.text.contains("new session"), "{}", notice.text);
    session.stop().unwrap();
}

#[test]
fn regression_a_turn_that_ends_leaves_no_call_running() {
    let directory = tempfile::tempdir().unwrap();
    let mut session = spawn("normal", directory.path());
    ready(&session);
    session.prompt("leave a call open").unwrap();
    let state = wait(&session, |state| state.stop_reason.is_some());
    assert_eq!(state.tool_calls[0].status, "cancelled");
    session.stop().unwrap();
}

#[test]
fn integration_drop_kills_the_adapter_and_its_descendants() {
    let directory = tempfile::tempdir().unwrap();
    let marker = directory.path().join("child.pid");
    let mut command = Command::new(env!("CARGO_BIN_EXE_orin-acp-fixture"));
    command
        .env("ORIN_ACP_FIXTURE_MODE", "child")
        .env("ORIN_ACP_FIXTURE_CHILD_PID", &marker);
    let session = AgentSession::spawn_command(Provider::Codex, command, directory.path()).unwrap();
    ready(&session);
    let deadline = Instant::now() + Duration::from_secs(5);
    while !marker.exists() {
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(10));
    }
    let child: u32 = fs::read_to_string(marker).unwrap().parse().unwrap();
    let parent = session.process_id();
    assert!(support::alive(parent) && support::alive(child));
    drop(session);
    assert!(support::ended(parent));
    assert!(support::ended(child));
}

#[test]
fn integration_parallel_agents_are_independent_and_input_is_validated() {
    let first_dir = tempfile::tempdir().unwrap();
    let second_dir = tempfile::tempdir().unwrap();
    let mut first = spawn("normal", first_dir.path());
    let mut second = spawn("normal", second_dir.path());
    ready(&first);
    ready(&second);
    assert!(first.prompt("").is_err());
    let too_long = first.prompt(&"x".repeat(131_073)).unwrap_err();
    assert!(too_long.to_string().contains("128 KiB"), "{too_long}");
    assert!(first.cancel().is_err());
    first.prompt("hold").unwrap();
    assert!(first.prompt("second overlapping prompt").is_err());
    second.prompt("An independent prompt.").unwrap();
    let state = wait(&second, |state| {
        state.status == AgentStatus::Ready && !state.messages.is_empty()
    });
    assert!(!state.messages.iter().any(|message| message.text == "hold"));
    first.cancel().unwrap();
    ready(&first);
    first.stop().unwrap();
    second.stop().unwrap();
    second.stop().unwrap();
}

#[test]
#[ignore = "requires explicit ORIN_LIVE_AGENT=claude|codex|gemini and a real ACP adapter; no model prompt is sent"]
fn live_installed_adapter_negotiates_acp_without_a_model_prompt() {
    let name = std::env::var("ORIN_LIVE_AGENT")
        .expect("Explicitly select ORIN_LIVE_AGENT before running this ignored test.");
    let provider = serde_json::from_str::<Provider>(&format!("\"{name}\""))
        .expect("Select claude, codex, or gemini.");
    let directory = tempfile::tempdir().unwrap();
    let path = tool_path(&[], Discovery::Installations);
    let mut session =
        AgentSession::spawn_in_path(provider, directory.path(), path.as_deref()).unwrap();
    // Offline fixtures answer immediately; a real adapter may need the full download/startup deadline.
    let state = support::wait_for(&session, Duration::from_secs(310), |state| {
        matches!(
            state.status,
            AgentStatus::Ready | AgentStatus::AuthRequired | AgentStatus::Failed
        )
    });
    // A signed-out adapter has still negotiated ACP: authentication is a supported outcome.
    // This is a handshake test, not authorization to sign in or send a model prompt.
    match state.status {
        AgentStatus::Ready => assert!(state.session_id.is_some()),
        AgentStatus::AuthRequired => {
            assert!(state.session_id.is_none());
            assert!(
                state
                    .error
                    .as_deref()
                    .is_some_and(|error| error.contains("Sign in"))
            );
        }
        other => panic!("live ACP negotiation failed: {other:?}: {:?}", state.error),
    }
    session.stop().unwrap();
}

/// The engine sleeps until an event, so an adapter's exit must still fail the session at once,
/// not on the next timer tick.
#[test]
fn integration_an_adapters_exit_fails_the_session_at_once() {
    let directory = tempfile::tempdir().unwrap();
    let mut session = spawn("crash", directory.path());
    ready(&session);
    let process = session.process_id();
    session.prompt("Trigger fixture failure.").unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    while support::alive(process) {
        assert!(Instant::now() < deadline, "the fixture did not exit");
        thread::sleep(Duration::from_millis(1));
    }
    support::wait_for(&session, PROMPT, |state| {
        state.status == AgentStatus::Failed
    });
    session.stop().unwrap();
}

#[test]
fn integration_stopping_a_session_ends_every_thread_at_once() {
    // A thread that ignores the stop holds every `stop` for the whole join limit; a starved
    // machine only delays some of them, so one of three sessions stopping inside it is enough.
    let mut took = Vec::new();
    for _ in 0..3 {
        let time = stop_time();
        took.push(time);
        if time < orin_process::WORKER_JOIN_LIMIT {
            return;
        }
    }
    panic!("every stop waited out the join limit: {took:?}");
}

/// How long stopping a fresh, ready session takes.
fn stop_time() -> Duration {
    let directory = tempfile::tempdir().unwrap();
    let mut session = spawn("normal", directory.path());
    ready(&session);
    let stopping = Instant::now();
    session.stop().unwrap();
    let took = stopping.elapsed();
    assert_eq!(session.snapshot().status, AgentStatus::Stopped);
    took
}
