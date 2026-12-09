// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 05:41:49.805515
//+ Revised: 	2026/11/30 05:41:49.805515
// -----------------------------------------------------------------------------

//! The agent's slash commands: each update replaces the list, which stays bounded.

use super::*;
use crate::{AvailableCommand, state::MAX_COMMANDS};

fn offer(commands: Value) -> Value {
    json!({"sessionId":"session","update":{"sessionUpdate":"available_commands_update",
        "availableCommands":commands}})
}

fn names(state: &AgentSnapshot) -> Vec<&str> {
    state
        .commands
        .iter()
        .map(|command| command.name.as_str())
        .collect()
}

#[test]
fn unit_commands_update_replaces_the_list() {
    let mut state = working();
    updates::apply(
        &mut state,
        &offer(json!([
            {"name":"review","description":"Review the current changes"},
            {"name":"web","description":"Search the web","input":{"hint":"query"}}
        ])),
    )
    .unwrap();
    assert_eq!(
        state.commands[1],
        AvailableCommand {
            name: "web".into(),
            description: "Search the web".into(),
            hint: Some("query".into()),
        }
    );
    assert_eq!(state.commands[0].hint, None);
    updates::apply(
        &mut state,
        &offer(json!([{"name":"/plan","description":"Plan"}])),
    )
    .unwrap();
    assert_eq!(names(&state), ["plan"], "replaced, with its `/` dropped");
    assert!(
        state.messages.is_empty(),
        "commands are not conversation text"
    );
}

#[test]
fn unit_a_nameless_command_is_skipped() {
    let mut state = working();
    let offered = json!([
        {"description":"No name"},
        {"name":"","description":"Empty name"},
        {"name":"init","description":"Write the project notes"}
    ]);
    updates::apply(&mut state, &offer(offered)).unwrap();
    assert_eq!(names(&state), ["init"]);
}

#[test]
fn unit_past_200_commands_the_rest_are_dropped() {
    let mut state = working();
    let long = "d".repeat(64 * 1024);
    let offered: Vec<Value> = (0..=MAX_COMMANDS)
        .map(|index| json!({"name": format!("c{index}"), "description": long}))
        .collect();
    updates::apply(&mut state, &offer(json!(offered))).unwrap();
    assert_eq!(state.commands.len(), MAX_COMMANDS);
    assert_eq!(
        state.commands.last().unwrap().name,
        format!("c{}", MAX_COMMANDS - 1)
    );
    assert!(
        state.commands[0].description.len() < long.len(),
        "a description is cut as other agent text is"
    );
}

#[test]
fn unit_commands_without_a_list_are_malformed() {
    let mut state = working();
    updates::apply(
        &mut state,
        &offer(json!([{"name":"review","description":"r"}])),
    )
    .unwrap();
    for malformed in [json!(null), json!({"name":"review"})] {
        assert!(updates::apply(&mut state, &offer(malformed.clone())).is_err());
        updates::apply_or_skip(&mut state, &offer(malformed)).unwrap();
        assert_eq!(names(&state), ["review"], "the list stays as it was");
    }
    let bare =
        json!({"sessionId":"session","update":{"sessionUpdate":"available_commands_update"}});
    assert!(updates::apply(&mut state, &bare).is_err());
    updates::apply(&mut state, &offer(json!([]))).unwrap();
    assert!(state.commands.is_empty(), "an empty list is an answer");
}
