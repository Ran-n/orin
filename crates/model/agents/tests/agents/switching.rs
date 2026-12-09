/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 03:18:52.062399
+ Revised: 	2026/12/02 18:01:31.089490
*/

//! Carrying a conversation over to another engine, with two fixture engines: the history and its
//! images stay, the old process is gone, the handoff's turn shows nothing, and the next message
//! reaches the new engine; a switch that fails leaves the old session working and says why.

use super::support::{ended, ready, spawn, wait, wait_for};
use orin_agents::{
    AgentSession, AgentStatus, EngineSwitch, ImageAttachment, MessageRole, ModelPick, Prompt,
    Provider, SwitchStep,
};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nimage";
/// Longer than two fixture starts take on a loaded machine.
const LIMIT: Duration = Duration::from_secs(20);

/// A fixture standing in for `engine`, in `mode`.
fn engine(engine: Provider, mode: &str, directory: &Path) -> AgentSession {
    let mut command = engine.stand_in(env!("CARGO_BIN_EXE_orin-acp-fixture").as_ref());
    command.env("ORIN_ACP_FIXTURE_MODE", mode);
    AgentSession::spawn_command(engine, command, directory).unwrap()
}

fn pick(value: &str) -> ModelPick {
    ModelPick {
        option: "model".into(),
        value: value.into(),
    }
}

/// Step `switch` until it is ready or has failed.
fn run(switch: &mut EngineSwitch) -> SwitchStep {
    let deadline = Instant::now() + LIMIT;
    loop {
        let step = switch.step();
        if step != SwitchStep::Waiting {
            return step;
        }
        assert!(Instant::now() < deadline, "the switch never ended");
        thread::sleep(Duration::from_millis(10));
    }
}

/// What the fixture answers a message with one image.
const ANSWER: &str = "Saw 1 images: image/png.";

/// A Claude conversation of one message with an image, answered.
fn talked(directory: &Path) -> AgentSession {
    let session = spawn("normal", directory);
    ready(&session);
    let image = ImageAttachment::new("shot.png", PNG.to_vec()).unwrap();
    session
        .send(Prompt {
            images: vec![image],
            ..Prompt::text("Fix the greeting")
        })
        .unwrap();
    wait(&session, |state| {
        state.status == AgentStatus::Ready && state.messages.len() == 2
    });
    session
}

/// A Claude conversation moved to Codex: the new session, and the image sent before the move.
fn moved_to_codex(directory: &Path) -> (AgentSession, PathBuf) {
    let old = talked(directory);
    let old_process = old.process_id();
    let sent = &old.snapshot().messages[0].attachments[0];
    let image = sent.stored.clone().unwrap();
    let new = engine(Provider::Codex, "normal", directory);
    let mut switch = EngineSwitch::new(new, pick("gpt-fixture-mini"), old.snapshot());
    assert_eq!(run(&mut switch), SwitchStep::Ready);
    let old = Mutex::new(old);
    let new = switch.finish(&old);
    old.into_inner().unwrap().stop().unwrap();
    assert!(ended(old_process), "the old engine's process ended");
    assert!(
        image.is_file(),
        "the images sent stay with the conversation"
    );
    let new = Arc::into_inner(new).expect("the switch let go of it");
    (new.into_inner().unwrap(), image)
}

#[test]
fn integration_the_conversation_moves_to_another_engine_and_goes_on_there() {
    let directory = tempfile::tempdir().unwrap();
    let (mut new, image) = moved_to_codex(directory.path());
    let state = new.snapshot();
    let said: Vec<_> = state
        .messages
        .iter()
        .map(|message| (message.role, message.text.as_str()))
        .collect();
    let marker = (
        MessageRole::Switch,
        "Switched to GPT Fixture Mini · ChatGPT",
    );
    assert_eq!(
        said,
        [
            (MessageRole::User, "Fix the greeting"),
            (MessageRole::Agent, ANSWER),
            marker
        ],
        "the history stays, and the handoff's own turn shows nothing"
    );
    assert!(
        state.tool_calls.is_empty(),
        "the handoff's look at a file isn't shown"
    );
    assert_eq!(state.provider, Provider::Codex);
    new.prompt("what came before").unwrap();
    let state = wait(&new, |state| {
        state.status == AgentStatus::Ready && state.messages.len() == 5
    });
    assert_eq!(
        state.messages[4].text,
        format!("I was handed: Assistant: {ANSWER}"),
        "the next message reached the new engine, which had the conversation"
    );
    new.stop().unwrap();
    assert!(!image.exists(), "the images go when the new session stops");
}

/// The old session, still answering after a switch that failed.
fn still_works(old: &AgentSession) {
    old.prompt("again").unwrap();
    wait_for(old, LIMIT, |state| {
        state.status == AgentStatus::Ready && state.messages.len() == 5
    });
}

fn failed_switch(mode: &str, model: &str) -> String {
    let directory = tempfile::tempdir().unwrap();
    let mut old = talked(directory.path());
    let new = engine(Provider::Claude, mode, directory.path());
    let mut switch = EngineSwitch::new(new, pick(model), old.snapshot());
    let new_process = switch.session().lock().unwrap().process_id();
    let SwitchStep::Failed(reason) = run(&mut switch) else {
        panic!("the switch should fail in {mode}");
    };
    switch.session().lock().unwrap().stop().unwrap();
    assert!(ended(new_process), "the new engine was ended");
    still_works(&old);
    assert!(
        old.snapshot()
            .messages
            .iter()
            .all(|message| message.role != MessageRole::Switch),
        "no switch is marked"
    );
    old.stop().unwrap();
    reason
}

#[test]
fn integration_an_engine_that_isnt_signed_in_leaves_the_old_session() {
    let reason = failed_switch("auth", "fixture-deep");
    assert!(reason.contains("isn't signed in"), "{reason}");
}

#[test]
fn integration_a_refused_model_leaves_the_old_session() {
    let reason = failed_switch("normal", "fixture-unavailable");
    assert!(reason.contains("didn't take the model"), "{reason}");
    assert!(reason.contains("not available"), "{reason}");
}

#[test]
fn integration_a_refused_handoff_leaves_the_old_session() {
    let reason = failed_switch("refuse-handoff", "fixture-deep");
    assert!(
        reason.contains("couldn't take the conversation"),
        "{reason}"
    );
}

#[test]
fn integration_a_tool_the_new_engine_asks_for_during_the_handoff_is_refused() {
    let directory = tempfile::tempdir().unwrap();
    let mut old = talked(directory.path());
    let new = engine(Provider::Codex, "ask-in-handoff", directory.path());
    let mut switch = EngineSwitch::new(new, pick("gpt-fixture"), old.snapshot());
    assert_eq!(run(&mut switch), SwitchStep::Ready);
    let state = switch.session().lock().unwrap().snapshot();
    assert!(state.pending_permissions.is_empty(), "nobody is asked");
    assert!(state.tool_calls.is_empty() && state.messages.is_empty());
    assert!(
        !directory.path().join("src/main.rs").exists(),
        "the edit was refused"
    );
    switch.session().lock().unwrap().stop().unwrap();
    old.stop().unwrap();
}
