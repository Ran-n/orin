// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 02:30:19.743846
//+ Revised: 	2026/11/24 07:47:33.443679
// -----------------------------------------------------------------------------

//! How long the agent thought: a reasoning run's start and end, and the seconds shown.

use super::*;
use crate::{AgentMessage, MessageRole};
use std::time::{Duration, SystemTime};

fn thought_chunk(text: &str) -> Value {
    json!({"sessionId":"session","update":{"sessionUpdate":"agent_thought_chunk",
        "content":{"type":"text","text":text}}})
}

fn reply_chunk(text: &str) -> Value {
    json!({"sessionId":"session","update":{"sessionUpdate":"agent_message_chunk",
        "content":{"type":"text","text":text}}})
}

fn timed(started: u64, finished: Option<u64>) -> AgentMessage {
    let at = |millis| SystemTime::UNIX_EPOCH + Duration::from_millis(millis);
    AgentMessage {
        started: Some(at(started)),
        finished: finished.map(at),
        ..AgentMessage::new(MessageRole::Thought, "thinking")
    }
}

#[test]
fn unit_thought_seconds_round_and_are_at_least_one() {
    assert_eq!(timed(0, Some(200)).thought_seconds(), Some(1));
    assert_eq!(timed(0, Some(4_400)).thought_seconds(), Some(4));
    assert_eq!(timed(0, Some(4_600)).thought_seconds(), Some(5));
    assert_eq!(timed(0, None).thought_seconds(), None, "still thinking");
    let reply = AgentMessage {
        role: MessageRole::Agent,
        ..timed(0, Some(3_000))
    };
    assert_eq!(reply.thought_seconds(), None);
    assert_eq!(
        AgentMessage::new(MessageRole::Thought, "old").thought_seconds(),
        None
    );
}

#[test]
fn unit_several_chunks_are_one_run_that_ends_at_the_next_update() {
    let mut state = working();
    updates::apply(&mut state, &thought_chunk("first ")).unwrap();
    updates::apply(&mut state, &thought_chunk("second")).unwrap();
    assert_eq!(state.messages.len(), 1);
    assert!(state.messages[0].started.is_some());
    assert!(state.messages[0].finished.is_none(), "still thinking");
    updates::apply(&mut state, &reply_chunk("Done.")).unwrap();
    let thought = &state.messages[0];
    assert!(
        thought
            .finished
            .is_some_and(|end| end >= thought.started.unwrap())
    );
    assert_eq!(thought.thought_seconds(), Some(1));
    assert!(
        state.messages[1].finished.is_none(),
        "replies record no end"
    );
}

#[test]
fn regression_reports_about_the_session_do_not_end_reasoning() {
    // Usage, commands, options and late results arrive while the agent thinks; each used to fix
    // the seconds shown while the reasoning still streamed.
    let mut state = working();
    updates::tool_update(&mut state, &json!({"toolCallId":"early"})).unwrap();
    updates::apply(&mut state, &thought_chunk("first ")).unwrap();
    for report in [
        json!({"sessionUpdate":"usage_update"}),
        json!({"sessionUpdate":"available_commands_update"}),
        json!({"sessionUpdate":"config_option_update","configOptions":[]}),
        json!({"sessionUpdate":"tool_call_update","toolCallId":"early","status":"completed"}),
    ] {
        updates::apply(&mut state, &json!({"sessionId":"session","update":report})).unwrap();
        assert!(state.messages[0].finished.is_none(), "{report}");
    }
    updates::apply(&mut state, &thought_chunk("second")).unwrap();
    assert_eq!(state.messages[0].text, "first second");
}

#[test]
fn unit_a_new_call_or_a_request_for_permission_ends_reasoning() {
    let mut state = working();
    updates::apply(&mut state, &thought_chunk("thinking")).unwrap();
    updates::tool_update(&mut state, &json!({"toolCallId":"edit"})).unwrap();
    assert!(state.messages[0].finished.is_some());
    updates::apply(&mut state, &thought_chunk("again")).unwrap();
    assert!(state.messages[1].finished.is_none());
    permissions::receive(&mut state, &json!(1), &permission("allow")).unwrap();
    assert!(state.messages[1].finished.is_some());
}

#[test]
fn unit_reasoning_that_goes_on_has_not_ended() {
    let mut state = working();
    updates::apply(&mut state, &thought_chunk("first ")).unwrap();
    state.finish_thought();
    updates::apply(&mut state, &thought_chunk("second")).unwrap();
    assert_eq!(state.messages.len(), 1);
    assert!(state.messages[0].finished.is_none());
}

#[test]
fn unit_a_turn_ending_on_reasoning_ends_the_run() {
    let mut state = working();
    updates::apply(&mut state, &thought_chunk("only thinking")).unwrap();
    state.finish_thought();
    assert!(state.messages[0].finished.is_some());
}

#[test]
fn unit_times_survive_a_save_and_old_messages_load_without_them() {
    let message = timed(1_000, Some(3_000));
    let saved = serde_json::to_value(&message).unwrap();
    assert_eq!(
        serde_json::from_value::<AgentMessage>(saved).unwrap(),
        message
    );
    let old: AgentMessage = serde_json::from_value(json!({"role":"Thought","text":"t"})).unwrap();
    assert_eq!(old.started, None);
}
