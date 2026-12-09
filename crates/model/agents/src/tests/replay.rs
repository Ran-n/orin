/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:49:27.462081
+ Revised: 	2026/12/02 16:35:25.025764
*/

//! A conversation replayed by `session/load`: the user's messages come from the agent while it
//! replays, without times, and are ignored again once the load is answered.

use super::*;
use crate::MessageRole;

fn said(state: &mut AgentSnapshot, kind: &str, text: &str) {
    let update = json!({"sessionUpdate":kind,"content":{"type":"text","text":text}});
    updates::apply(state, &json!({"sessionId":"session","update":update})).unwrap();
}

#[test]
fn unit_during_a_load_the_users_chunks_build_untimed_user_messages() {
    let mut state = working();
    state.replaying = true;
    said(&mut state, "user_message_chunk", "Earlier ");
    said(&mut state, "user_message_chunk", "question");
    said(&mut state, "agent_message_chunk", "Earlier answer.");
    said(&mut state, "user_message_chunk", "Next question");
    let roles: Vec<_> = state
        .messages
        .iter()
        .map(|message| (message.role, message.text.as_str()))
        .collect();
    assert_eq!(
        roles,
        [
            (MessageRole::User, "Earlier question"),
            (MessageRole::Agent, "Earlier answer."),
            (MessageRole::User, "Next question")
        ]
    );
    assert!(
        state
            .messages
            .iter()
            .all(|message| message.started.is_none()),
        "replayed messages have no time"
    );
    assert_eq!(state.task_title().as_deref(), Some("Earlier question"));
}

#[test]
fn unit_after_the_load_the_users_chunks_are_ignored_again() {
    let mut state = working();
    said(&mut state, "user_message_chunk", "echoed");
    assert!(state.messages.is_empty());
    said(&mut state, "agent_message_chunk", "live");
    assert!(
        state.messages[0].started.is_some(),
        "live messages keep their time"
    );
}

#[test]
fn unit_a_given_title_takes_the_place_of_the_first_message() {
    let mut state = working();
    state.user_message(
        "first line
more",
        Vec::new(),
    );
    assert_eq!(state.task_title().as_deref(), Some("first line"));
    state.title = Some("Named".into());
    assert_eq!(state.task_title().as_deref(), Some("Named"));
}

#[test]
fn unit_the_agents_title_is_kept_cleared_by_null_and_cut() {
    let mut state = working();
    let info = |title: serde_json::Value| json!({"sessionId":"session","update":{"sessionUpdate":"session_info_update","title":title}});
    state.user_message("look at this", Vec::new());
    updates::apply(&mut state, &info(json!("Fix the login page"))).unwrap();
    assert_eq!(state.task_title().as_deref(), Some("Fix the login page"));
    updates::apply(
        &mut state,
        &json!({"sessionId":"session","update":{"sessionUpdate":"session_info_update"}}),
    )
    .unwrap();
    assert_eq!(
        state.agent_title.as_deref(),
        Some("Fix the login page"),
        "no title: unchanged"
    );
    state.title = Some("Mine".into());
    assert_eq!(
        state.task_title().as_deref(),
        Some("Mine"),
        "the user's name comes first"
    );
    state.title = None;
    updates::apply(&mut state, &info(json!(null))).unwrap();
    assert_eq!(
        state.task_title().as_deref(),
        Some("look at this"),
        "null clears it"
    );
    updates::apply(&mut state, &info(json!("x".repeat(200)))).unwrap();
    assert_eq!(
        state.task_title().unwrap().chars().count(),
        crate::summary::TASK_TITLE_LENGTH
    );
}
