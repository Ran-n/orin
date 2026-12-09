/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:38.261706
+ Revised: 	2026/12/02 16:35:25.055230
*/

//! Applying the agent's updates: messages, tool calls and plans, with no limit on how long a
//! conversation grows and no copying of what an update leaves alone.

use super::*;
use crate::MessageRole;
use std::{path::PathBuf, sync::Arc};

#[test]
fn regression_completed_tool_update_retains_diff_paths_from_pending_update() {
    // Completion updates are partial; losing the earlier diff hid the changed file.
    let mut state = working();
    updates::tool_update(
        &mut state,
        &json!({"toolCallId":"edit","kind":"edit","status":"pending", "content":[
        {"type":"diff","path":"/project/main.rs","oldText":"old","newText":"new"}]}),
    )
    .unwrap();
    assert!(state.changed_files.is_empty());
    updates::tool_update(
        &mut state,
        &json!({"toolCallId":"edit","status":"completed"}),
    )
    .unwrap();
    assert_eq!(
        state.changed_files,
        vec![std::path::PathBuf::from("/project/main.rs")]
    );
    let diff = &state.tool_calls[0].diffs[0];
    assert_eq!(
        (diff.old_text.as_str(), diff.new_text.as_str()),
        ("old", "new")
    );
    assert!(
        state.tool_calls[0].content.is_empty(),
        "a diff isn't text to read"
    );
}

#[test]
fn unit_updates_handle_chunk_types_plans_and_reject_other_sessions() {
    let mut state = working();
    updates::apply(&mut state, &json!({"sessionId":"session","update":{"sessionUpdate":"agent_message_chunk","content":{"type":"resource_link","name":"Readme","uri":"file:///README.md"}}})).unwrap();
    assert!(state.messages[0].text.contains("Readme"));
    updates::apply(&mut state, &json!({"sessionId":"session","update":{"sessionUpdate":"plan","entries":[{"status":"pending","content":"Run tests"}]}})).unwrap();
    assert_eq!(state.plan[0].content, "Run tests");
    assert_eq!(state.plan[0].status, "pending");
    // A later plan replaces the earlier one instead of being appended to the conversation.
    updates::apply(&mut state, &json!({"sessionId":"session","update":{"sessionUpdate":"plan","entries":[{"status":"completed","content":"Run tests"},{"content":"Ship"}]}})).unwrap();
    assert_eq!(state.plan.len(), 2);
    assert_eq!(state.plan[0].status, "completed");
    assert_eq!(state.plan[1].status, "pending");
    assert_eq!(state.messages.len(), 1, "plans are not conversation text");
    let oversized: Vec<_> = (0..=super::super::state::MAX_PLAN_ENTRIES)
        .map(|index| json!({"content": index.to_string()}))
        .collect();
    assert!(
        updates::apply(
            &mut state,
            &json!({"sessionId":"session","update":{"sessionUpdate":"plan","entries":oversized}})
        )
        .is_err()
    );
    assert_eq!(
        state.plan.len(),
        2,
        "a refused plan leaves the last one in place"
    );
    assert!(
        updates::apply(
            &mut state,
            &json!({"sessionId":"other","update":{"sessionUpdate":"agent_message_chunk"}})
        )
        .is_err()
    );
}

#[test]
fn regression_a_malformed_update_is_skipped_and_the_session_goes_on() {
    // One update Orin couldn't read used to end the whole session and lose the turn.
    let mut state = working();
    for malformed in [
        json!({"sessionId":"session","update":{"sessionUpdate":"tool_call_update","status":"completed"}}),
        json!({"sessionId":"session","update":{"sessionUpdate":"plan"}}),
        json!({"sessionId":"session","update":{}}),
        json!({"sessionId":"someone-else","update":{"sessionUpdate":"agent_message_chunk"}}),
    ] {
        assert!(
            updates::apply(&mut state, &malformed).is_err(),
            "{malformed}"
        );
        updates::apply_or_skip(&mut state, &malformed).unwrap();
    }
    assert!(state.messages.is_empty() && state.tool_calls.is_empty() && state.plan.is_empty());
}

#[test]
fn regression_an_options_update_without_options_keeps_the_pickers() {
    let mut state = working();
    let options = json!([{"id":"model","category":"model","currentValue":"a",
        "options":[{"value":"a"},{"value":"b"}]}]);
    let update = |options: Value| json!({"sessionId":"session","update":{"sessionUpdate":"config_option_update","configOptions":options}});
    updates::apply_or_skip(&mut state, &update(options)).unwrap();
    for malformed in [json!(null), json!({"id":"model"})] {
        assert!(updates::apply(&mut state, &update(malformed.clone())).is_err());
        updates::apply_or_skip(&mut state, &update(malformed)).unwrap();
        assert_eq!(state.config_options.len(), 1);
    }
    updates::apply_or_skip(&mut state, &update(json!([]))).unwrap();
    assert!(
        state.config_options.is_empty(),
        "an empty list is an answer"
    );
}

#[test]
fn regression_one_tool_call_cannot_report_unbounded_paths() {
    // 50,000 locations in one update used to cost over a billion path comparisons under the
    // state lock.
    let mut state = working();
    let locations: Vec<_> = (0..5_000)
        .map(|index| json!({"path": format!("/project/file-{index}.rs")}))
        .collect();
    let diffs: Vec<_> = (0..5_000)
        .map(|index| json!({"type":"diff","path":format!("/project/diff-{index}.rs"),"oldText":"","newText":""}))
        .collect();
    updates::tool_update(
        &mut state,
        &json!({"toolCallId":"edit","kind":"edit","status":"completed","locations":locations,"content":diffs}),
    )
    .unwrap();
    assert_eq!(state.tool_calls[0].locations.len(), updates::MAX_TOOL_PATHS);
    assert_eq!(
        state.tool_calls[0].diff_paths.len(),
        updates::MAX_TOOL_PATHS
    );
    assert_eq!(state.changed_files.len(), 2 * updates::MAX_TOOL_PATHS);
}

#[test]
fn unit_tool_calls_split_the_reply_where_they_happened() {
    let mut state = working();
    let chunk = |text: &str| json!({"sessionId":"session","update":{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":text}}});
    updates::apply(&mut state, &chunk("Reading ")).unwrap();
    updates::apply(&mut state, &chunk("the file.")).unwrap();
    updates::tool_update(&mut state, &json!({"toolCallId":"read","kind":"read"})).unwrap();
    updates::apply(&mut state, &chunk("Now editing.")).unwrap();
    // A later update to the same call must not move it or split the reply again.
    updates::tool_update(
        &mut state,
        &json!({"toolCallId":"read","status":"completed"}),
    )
    .unwrap();
    updates::apply(&mut state, &chunk(" Done.")).unwrap();
    let texts: Vec<_> = state
        .messages
        .iter()
        .map(|message| message.text.as_str())
        .collect();
    assert_eq!(texts, ["Reading the file.", "Now editing. Done."]);
    assert_eq!(state.tool_calls[0].after_message, 1);
}

/// A chunk of the agent's reply, as the adapter streams it.
fn chunk(text: &str) -> Value {
    json!({"sessionId":"session","update":{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":text}}})
}

#[test]
fn regression_a_long_conversation_is_never_refused() {
    // Past 2 MiB of text, 1,000 messages or 1,000 tool calls, the session ended with
    // "start a new session".
    let mut state = working();
    let long = "x".repeat(3 * 1_024 * 1_024);
    updates::apply(&mut state, &chunk(&long)).unwrap();
    for index in 0..1_500 {
        let call = json!({"toolCallId":format!("call-{index}"),"status":"completed"});
        updates::tool_update(&mut state, &call).unwrap();
        updates::apply(&mut state, &chunk("more")).unwrap();
        state.user_message("next", Vec::new());
    }
    assert_eq!(state.tool_calls.len(), 1_500);
    assert_eq!(state.messages.len(), 1 + 2 * 1_500);
    assert_eq!(state.messages[0].text.len(), long.len());
    assert_eq!(state.error, None);
}

#[test]
fn unit_a_snapshot_shares_what_later_updates_leave_alone() {
    let mut state = working();
    updates::apply(&mut state, &chunk("Reading.")).unwrap();
    updates::tool_update(
        &mut state,
        &json!({"toolCallId":"read","status":"completed"}),
    )
    .unwrap();
    updates::apply(&mut state, &chunk("Now ")).unwrap();
    let older = state.clone();
    updates::apply(&mut state, &chunk("editing.")).unwrap();
    assert!(Arc::ptr_eq(&older.messages[0], &state.messages[0]));
    assert!(Arc::ptr_eq(&older.tool_calls[0], &state.tool_calls[0]));
    // The message that grew is copied, and the older snapshot keeps what it showed.
    assert!(!Arc::ptr_eq(&older.messages[1], &state.messages[1]));
    assert_eq!(older.messages[1].text, "Now ");
    assert_eq!(state.messages[1].text, "Now editing.");
}

#[test]
fn unit_ending_a_turn_copies_only_the_calls_it_stops() {
    let mut state = working();
    updates::tool_update(
        &mut state,
        &json!({"toolCallId":"done","status":"completed"}),
    )
    .unwrap();
    updates::tool_update(
        &mut state,
        &json!({"toolCallId":"run","status":"in_progress"}),
    )
    .unwrap();
    let older = state.clone();
    state.end_turn();
    assert!(Arc::ptr_eq(&older.tool_calls[0], &state.tool_calls[0]));
    assert_eq!(state.tool_calls[1].status, crate::tool_status::STOPPED);
    assert_eq!(older.tool_calls[1].status, "in_progress");
}

#[test]
fn unit_a_message_the_user_sends_starts_unshared() {
    let mut state = working();
    let older = state.clone();
    state.user_message("look", Vec::new());
    assert!(older.messages.is_empty());
    assert_eq!(state.messages[0].role, MessageRole::User);
    assert_eq!(Arc::strong_count(&state.messages[0]), 1);
}

#[test]
fn unit_an_accepted_file_changed_again_needs_review_again() {
    let mut state = working();
    let edit = |state: &mut AgentSnapshot, id: &str, status: &str| {
        updates::tool_update(
            state,
            &json!({"toolCallId":id,"kind":"edit","status":status,"content":[
            {"type":"diff","path":"/project/main.rs","oldText":"old","newText":"new"}]}),
        )
        .unwrap();
    };
    edit(&mut state, "first", "completed");
    state.reviewed_files.push(PathBuf::from("/project/main.rs"));
    assert_eq!(state.files_to_review(), 0);
    // A repeated update of the finished call doesn't take the acceptance back.
    edit(&mut state, "first", "completed");
    assert_eq!(state.files_to_review(), 0);
    edit(&mut state, "second", "pending");
    assert_eq!(state.files_to_review(), 0, "not until the change is made");
    edit(&mut state, "second", "completed");
    assert_eq!(state.files_to_review(), 1);
    assert!(state.reviewed_files.is_empty());
}
