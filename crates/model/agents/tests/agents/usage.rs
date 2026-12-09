/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:16:49.487536
+ Revised: 	2026/12/02 16:35:25.545169
*/

//! Usage reports through a real adapter process: the fixture's turns fill the context, and an
//! agent that sends none leaves the snapshot without a reading.

use super::support::{ready, spawn, wait};
use orin_agents::{
    AgentStatus, Cost,
    fixture::{CONTEXT_SIZE, PER_TURN},
};

/// Send `text` and wait for the turn to end with `turns` answered turns in the conversation.
fn turn(
    session: &orin_agents::AgentSession,
    text: &str,
    turns: usize,
) -> orin_agents::AgentSnapshot {
    session.prompt(text).unwrap();
    wait(session, |state| {
        state.status == AgentStatus::Ready
            && state
                .messages
                .iter()
                .filter(|message| message.text == "I can update src/main.rs.")
                .count()
                == turns
    })
}

#[test]
fn integration_two_turns_read_60000_of_200000_with_their_cost() {
    let directory = tempfile::tempdir().unwrap();
    let mut session = spawn("normal", directory.path());
    ready(&session);
    turn(&session, "first", 1);
    let state = turn(&session, "second", 2);
    let usage = state.usage.expect("the fixture reports usage");
    assert_eq!((usage.used, usage.size), (2 * PER_TURN, CONTEXT_SIZE));
    assert_eq!((usage.used, usage.size), (60_000, 200_000));
    assert_eq!(
        usage.cost,
        Some(Cost {
            amount: "0.1".into(),
            currency: "USD".into()
        })
    );
    assert_eq!(state.context_window, Some(200_000));
    session.stop().unwrap();
}

#[test]
fn integration_an_agent_that_reports_no_usage_shows_none() {
    let directory = tempfile::tempdir().unwrap();
    let mut session = spawn("no-usage", directory.path());
    ready(&session);
    let state = turn(&session, "first", 1);
    assert_eq!(state.usage, None);
    session.stop().unwrap();
}
