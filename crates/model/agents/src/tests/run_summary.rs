// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 02:30:19.813653
//+ Revised: 	2026/11/24 07:47:31.547586
// -----------------------------------------------------------------------------

//! The one line a run of tool calls folds into.

use crate::{RunState, ToolCall, run_summary};

fn call(kind: &str, status: &str, title: &str) -> ToolCall {
    ToolCall {
        id: title.into(),
        title: title.into(),
        kind: kind.into(),
        status: status.into(),
        ..ToolCall::default()
    }
}

fn text(calls: &[ToolCall]) -> String {
    run_summary(&calls.iter().collect::<Vec<_>>()).text
}

#[test]
fn unit_each_kind_reads_in_singular_and_plural() {
    let cases = [
        ("read", "Read 1 file", "Read 2 files"),
        ("edit", "Edited 1 file", "Edited 2 files"),
        ("delete", "Deleted 1 file", "Deleted 2 files"),
        ("move", "Moved 1 file", "Moved 2 files"),
        ("search", "Searched once", "Searched 2 times"),
        ("execute", "Ran 1 command", "Ran 2 commands"),
        ("fetch", "Fetched 1 page", "Fetched 2 pages"),
        ("think", "Thought once", "Thought 2 times"),
        ("", "Used 1 tool", "Used 2 tools"),
        ("teleport", "Used 1 tool", "Used 2 tools"),
    ];
    for (kind, one, two) in cases {
        let single = [call(kind, "completed", "a")];
        let double = [call(kind, "completed", "a"), call(kind, "completed", "b")];
        assert_eq!(text(&single), one, "{kind}");
        assert_eq!(text(&double), two, "{kind}");
    }
}

#[test]
fn unit_mixed_kinds_keep_first_seen_order() {
    let calls = [
        call("read", "completed", "a"),
        call("execute", "completed", "b"),
        call("read", "completed", "c"),
        call("edit", "completed", "d"),
    ];
    assert_eq!(text(&calls), "Read 2 files, ran 1 command, edited 1 file");
}

#[test]
fn unit_failures_are_counted_and_running_wins_the_dot() {
    let failed = [
        call("read", "completed", "a"),
        call("execute", "failed", "b"),
    ];
    let summary = run_summary(&failed.iter().collect::<Vec<_>>());
    assert_eq!((summary.state, summary.failed), (RunState::Failed, 1));
    let running = [
        call("execute", "failed", "a"),
        call("execute", "pending", "b"),
    ];
    assert_eq!(
        run_summary(&running.iter().collect::<Vec<_>>()).state,
        RunState::Running
    );
    let done = [call("read", "completed", "a")];
    assert_eq!(
        run_summary(&done.iter().collect::<Vec<_>>()).state,
        RunState::Done
    );
}

#[test]
fn regression_a_run_left_unfinished_is_stopped_with_no_live_title() {
    let calls = [
        call("read", "completed", "a"),
        call("execute", "cancelled", "b"),
    ];
    let summary = run_summary(&calls.iter().collect::<Vec<_>>());
    assert_eq!((summary.state, summary.live), (RunState::Stopped, None));
    let failed = [
        call("read", "failed", "a"),
        call("execute", "cancelled", "b"),
    ];
    assert_eq!(
        run_summary(&failed.iter().collect::<Vec<_>>()).state,
        RunState::Failed,
        "a failure is worth more notice"
    );
}

#[test]
fn unit_a_running_last_call_shows_its_title_cut_to_sixty() {
    let long = "x".repeat(80);
    let calls = [
        call("read", "completed", "a"),
        call("execute", "in_progress", &long),
    ];
    let live = run_summary(&calls.iter().collect::<Vec<_>>()).live.unwrap();
    assert_eq!(live.chars().count(), 60);
    assert!(live.ends_with('…'));
    let finished = [call("read", "completed", "a")];
    assert_eq!(run_summary(&finished.iter().collect::<Vec<_>>()).live, None);
}

#[test]
fn unit_an_empty_run_is_empty_and_done() {
    let summary = run_summary(&[]);
    assert_eq!(
        (summary.text.as_str(), summary.state, summary.live),
        ("", RunState::Done, None)
    );
}
