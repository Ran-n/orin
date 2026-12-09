// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 13:56:47.631165
//+ Revised: 	2026/11/29 18:34:13.929359
// -----------------------------------------------------------------------------

//! Tool call updates that arrive after their turn has ended.

use super::*;

/// A session whose turn ended with `reason` while the call `old` was open.
fn after_turn(reason: &str) -> AgentSnapshot {
    let mut state = working();
    updates::tool_update(&mut state, &json!({"toolCallId":"old"})).unwrap();
    state.stop_reason = Some(reason.into());
    state.end_turn();
    state.status = AgentStatus::Ready;
    state
}

/// The statuses of the session's calls after `old` and a new call report that they run.
fn statuses_after_late_updates(mut state: AgentSnapshot) -> Vec<String> {
    for id in ["old", "new"] {
        let update = json!({"toolCallId":id,"status":"in_progress"});
        updates::tool_update(&mut state, &update).unwrap();
    }
    state
        .tool_calls
        .into_iter()
        .map(|call| call.status.clone())
        .collect()
}

#[test]
fn regression_updates_after_a_cancelled_turn_leave_no_call_running() {
    // ACP has an agent send everything before it answers a cancel, so what comes later was
    // stopped too; it looked running until the next turn ended.
    let statuses = statuses_after_late_updates(after_turn("cancelled"));
    assert_eq!(statuses, ["cancelled", "cancelled"]);
}

#[test]
fn unit_a_late_result_still_replaces_the_mark_of_a_cancelled_turn() {
    let mut state = after_turn("cancelled");
    let update = json!({"toolCallId":"old","status":"completed"});
    updates::tool_update(&mut state, &update).unwrap();
    assert_eq!(state.tool_calls[0].status, "completed");
}

#[test]
fn unit_work_that_goes_on_after_a_finished_turn_is_shown_running() {
    let statuses = statuses_after_late_updates(after_turn("end_turn"));
    assert_eq!(statuses, ["in_progress", "in_progress"]);
}

#[test]
fn unit_a_call_made_in_the_turn_after_a_cancelled_one_is_running() {
    let mut state = after_turn("cancelled");
    state.status = AgentStatus::Working;
    let statuses = statuses_after_late_updates(state);
    assert_eq!(statuses, ["in_progress", "in_progress"]);
}
