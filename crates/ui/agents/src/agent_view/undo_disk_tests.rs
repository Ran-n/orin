/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 04:27:13.909211
+ Revised: 	2026/12/27 04:04:03.390080
*/

//! Reject on one change carried out: what it asks the shell, what it refuses, and what an undo
//! writes and tells.

use super::{
    AgentAction,
    undo::Mark,
    undo_tests::{change, conversation_in, drawn, edit_call, key, mark, show_calls},
};
use crate::agent_layout::diff_decision::control_id;
use gpui::TestAppContext;
use orin_agents::MessageRole;
use std::{cell::RefCell, fs, path::PathBuf, rc::Rc};

#[gpui::test]
fn component_confirming_asks_the_shell_to_undo(cx: &mut TestAppContext) {
    let root = tempfile::tempdir().unwrap();
    let (view, cx) = conversation_in(root.path(), cx);
    show_calls(
        &view,
        vec![edit_call("one", "completed", change(root.path(), "a", "b"))],
        cx,
    );
    let asked = Rc::new(RefCell::new(Vec::new()));
    let seen = asked.clone();
    cx.update(|_, cx| {
        cx.subscribe(&view, move |_, action: &AgentAction, _| {
            if let AgentAction::UndoChange(undo) = action {
                seen.borrow_mut().push(undo.clone());
            }
        })
        .detach();
    });
    view.update(cx, |view, cx| view.confirm_reject(key("one"), cx));
    cx.run_until_parked();
    let asked = asked.borrow();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].key, key("one"));
    assert_eq!(asked[0].reported, root.path().join("a.rs"));
    assert_eq!(mark(&view, &key("one"), cx), Some(Mark::Busy));
}

#[gpui::test]
fn component_a_later_change_to_the_same_lines_refuses_with_its_note(cx: &mut TestAppContext) {
    let root = tempfile::tempdir().unwrap();
    let (view, cx) = conversation_in(root.path(), cx);
    let calls = vec![
        edit_call(
            "one",
            "completed",
            change(root.path(), "run(1);", "run(2);"),
        ),
        edit_call(
            "two",
            "completed",
            change(root.path(), "run(2);", "run(3);"),
        ),
    ];
    show_calls(&view, calls, cx);
    view.update(cx, |view, cx| view.confirm_reject(key("one"), cx));
    cx.run_until_parked();
    assert_eq!(
        mark(&view, &key("one"), cx),
        Some(Mark::Note(crate::texts::changes::later_change().into()))
    );
    // The note leaves Reject there, for after the later change is rejected.
    assert!(drawn(&view, &control_id("reject", &key("one")), cx));
}

#[gpui::test]
fn component_an_undone_change_is_rejected_and_starts_the_draft(cx: &mut TestAppContext) {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("a.rs");
    fs::write(&path, "fn main() {}\n// first\n// second\n").unwrap();
    let (view, cx) = conversation_in(root.path(), cx);
    let calls = vec![
        edit_call("one", "completed", change(root.path(), "", "// first\n")),
        edit_call("two", "completed", change(root.path(), "", "// second\n")),
    ];
    show_calls(&view, calls.clone(), cx);
    let reverted = Rc::new(RefCell::new(Vec::new()));
    let seen = reverted.clone();
    cx.update(|_, cx| {
        cx.subscribe(&view, move |_, action: &AgentAction, _| {
            if let AgentAction::Reverted(path) = action {
                seen.borrow_mut().push(path.clone());
            }
        })
        .detach();
    });
    view.update(cx, |view, cx| view.undo_change(key("one"), cx));
    cx.run_until_parked();
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "fn main() {}\n// second\n"
    );
    assert_eq!(mark(&view, &key("one"), cx), Some(Mark::Rejected));
    assert_eq!(*reverted.borrow(), [PathBuf::from("a.rs")]);
    view.update(cx, |view, cx| {
        let draft = view.composer.read(cx).buffer().text().to_owned();
        assert_eq!(draft, "I undid your change to a.rs (line 2).\n");
        let noted = view.snapshot.messages.iter().any(|message| {
            message.role == MessageRole::Notice
                && message.text == "You undid the agent's change to a.rs (line 2)"
        });
        assert!(noted, "the conversation shows the undo");
    });
    // The test session holds no calls, so its snapshot replaced them: show them again.
    show_calls(&view, calls, cx);
    // Changes' Reject now undoes only the change left.
    view.read_with(cx, |view, _| assert_eq!(view.live_edits(&path).len(), 1));
}

#[gpui::test]
fn component_an_undo_the_file_no_longer_allows_says_why_and_writes_nothing(
    cx: &mut TestAppContext,
) {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("a.rs");
    fs::write(&path, "changed by hand\n").unwrap();
    let (view, cx) = conversation_in(root.path(), cx);
    show_calls(
        &view,
        vec![edit_call(
            "one",
            "completed",
            change(root.path(), "old", "new"),
        )],
        cx,
    );
    view.update(cx, |view, cx| view.undo_change(key("one"), cx));
    cx.run_until_parked();
    let Some(Mark::Note(note)) = mark(&view, &key("one"), cx) else {
        panic!("the block says why");
    };
    assert!(note.starts_with("Can't undo"), "{note}");
    assert_eq!(fs::read_to_string(&path).unwrap(), "changed by hand\n");
}
