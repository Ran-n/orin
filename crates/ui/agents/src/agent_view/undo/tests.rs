/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 04:27:13.866399
+ Revised: 	2026/12/27 04:04:03.294851
*/

//! Which later change stands in the way of undoing an earlier one, and what a failed undo says.

use super::{ChangeKey, Decisions, Mark, failure_text, later::touched_later};
use crate::agent_view::review::{change_undone_line, change_undone_notice};
use orin_agents::{AgentSnapshot, Provider, ToolCall, ToolDiff};
use orin_i18n::{Language, within};
use orin_project::{ProjectError, Reversed, RevertError, UndoneEdit};
use std::sync::Arc;

fn diff(path: &str, old_text: &str, new_text: &str) -> ToolDiff {
    ToolDiff {
        path: path.into(),
        old_text: old_text.into(),
        new_text: new_text.into(),
        shortened: false,
    }
}

/// A conversation whose calls made `diffs`, one call each, named `c0`, `c1`…
fn made(diffs: Vec<ToolDiff>) -> AgentSnapshot {
    let mut snapshot = AgentSnapshot::new(Provider::Claude);
    snapshot.tool_calls = diffs
        .into_iter()
        .enumerate()
        .map(|(index, diff)| {
            Arc::new(ToolCall {
                id: format!("c{index}"),
                status: "completed".into(),
                diffs: vec![diff],
                ..ToolCall::default()
            })
        })
        .collect();
    snapshot
}

fn first() -> ChangeKey {
    ChangeKey::new("c0", 0)
}

#[test]
fn unit_a_later_change_to_the_same_text_stands_in_the_way() {
    let snapshot = made(vec![
        diff("/p/a.rs", "run(1);", "run(2);"),
        diff("/p/a.rs", "    run(2);\n", "    run(3);\n"),
    ]);
    assert!(touched_later(&snapshot, &first(), &Decisions::default()));
}

#[test]
fn unit_a_later_change_inside_what_was_written_stands_in_the_way() {
    let snapshot = made(vec![
        diff("/p/a.rs", "", "fn one() {}\nfn two() {}\n"),
        diff("/p/a.rs", "fn two() {}", "fn three() {}"),
    ]);
    assert!(touched_later(&snapshot, &first(), &Decisions::default()));
}

#[test]
fn unit_a_later_change_elsewhere_in_the_file_is_no_matter() {
    let snapshot = made(vec![
        diff("/p/a.rs", "run(1);", "run(2);"),
        diff("/p/a.rs", "stop(1);", "stop(2);"),
    ]);
    assert!(!touched_later(&snapshot, &first(), &Decisions::default()));
}

#[test]
fn unit_another_files_change_is_no_matter() {
    let snapshot = made(vec![
        diff("/p/a.rs", "run(1);", "run(2);"),
        diff("/p/b.rs", "run(2);", "run(3);"),
    ]);
    assert!(!touched_later(&snapshot, &first(), &Decisions::default()));
}

#[test]
fn unit_an_earlier_change_is_no_matter() {
    let snapshot = made(vec![
        diff("/p/a.rs", "run(0);", "run(1);"),
        diff("/p/a.rs", "run(1);", "run(2);"),
    ]);
    let second = ChangeKey::new("c1", 0);
    assert!(!touched_later(&snapshot, &second, &Decisions::default()));
}

#[test]
fn unit_a_later_change_already_rejected_is_out_of_the_way() {
    let snapshot = made(vec![
        diff("/p/a.rs", "run(1);", "run(2);"),
        diff("/p/a.rs", "run(2);", "run(3);"),
    ]);
    let mut decisions = Decisions::default();
    decisions.set(ChangeKey::new("c1", 0), Mark::Rejected);
    assert!(!touched_later(&snapshot, &first(), &decisions));
}

#[test]
fn unit_a_later_change_in_the_same_call_counts() {
    let mut snapshot = made(vec![diff("/p/a.rs", "run(1);", "run(2);")]);
    let call = Arc::make_mut(&mut snapshot.tool_calls[0]);
    call.diffs.push(diff("/p/a.rs", "run(2);", "run(3);"));
    assert!(touched_later(&snapshot, &first(), &Decisions::default()));
}

#[test]
fn unit_a_change_no_longer_in_the_conversation_is_never_in_the_way() {
    let snapshot = made(Vec::new());
    assert!(!touched_later(&snapshot, &first(), &Decisions::default()));
}

#[test]
fn unit_a_refusal_says_why_in_the_block() {
    assert_eq!(
        failure_text(&RevertError::NotFound),
        "Can't undo: an edit's text isn't in the file any more"
    );
    let failed = failure_text(&RevertError::Project(ProjectError::Conflict));
    assert!(
        !failed.is_empty() && !failed.starts_with("Can't undo: An"),
        "{failed}"
    );
}

#[test]
fn unit_an_undo_is_noted_in_the_language_in_use_and_told_to_the_agent_in_english() {
    let undone = |lines| UndoneEdit {
        reversed: Reversed::Deleted,
        lines,
    };
    let (one, many, gone) = (undone(Some(4..=4)), undone(Some(4..=9)), undone(None));
    let notice = |edit| change_undone_notice("a.rs", edit);
    assert_eq!(
        notice(&one),
        "You undid the agent's change to a.rs (line 4)"
    );
    assert_eq!(
        notice(&many),
        "You undid the agent's change to a.rs (lines 4–9)"
    );
    let removed = "You undid the agent's change to a.rs, which removed the file";
    assert_eq!(notice(&gone), removed);
    let told = change_undone_line("a.rs", &many);
    assert_eq!(told, "I undid your change to a.rs (lines 4–9).");
    within(Language::Galician, || {
        let said = "Desfixeches o cambio do axente en a.rs (liñas 4–9)";
        assert_eq!(notice(&many), said);
        assert_eq!(change_undone_line("a.rs", &many), told);
    });
}
