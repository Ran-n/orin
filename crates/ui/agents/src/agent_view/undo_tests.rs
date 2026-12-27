/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 04:27:13.887512
+ Revised: 	2026/12/27 04:04:03.483776
*/

//! Accept and Reject on one change in a drawn conversation: what each offers and marks, and what
//! Reject asks; what the undo itself does is in `undo_disk_tests.rs`.

use super::{
    AgentView,
    component_tests::{show, snapshot},
    undo::{ChangeKey, Mark},
};
use crate::{agent_layout::diff_decision::control_id, test_session::session, texts::changes};
use gpui::{Entity, TestAppContext, VisualTestContext};
use orin_agents::{AgentStatus, ToolCall, ToolDiff};
use std::{
    fs,
    path::Path,
    sync::{Arc, Mutex},
};

/// A conversation about the project at `root`.
pub(super) fn conversation_in<'a>(
    root: &Path,
    cx: &'a mut TestAppContext,
) -> (Entity<AgentView>, &'a mut VisualTestContext) {
    let session = Arc::new(Mutex::new(session()));
    let root = root.to_owned();
    cx.add_window_view(|_, cx| AgentView::new(session, root, Default::default(), cx))
}

pub(super) fn edit_call(id: &str, status: &str, diff: ToolDiff) -> ToolCall {
    ToolCall {
        id: id.into(),
        title: "Update a.rs".into(),
        kind: "edit".into(),
        status: status.into(),
        diffs: vec![diff],
        after_message: 0,
        ..ToolCall::default()
    }
}

pub(super) fn change(root: &Path, old_text: &str, new_text: &str) -> ToolDiff {
    ToolDiff {
        path: root.join("a.rs").to_string_lossy().into_owned(),
        old_text: old_text.into(),
        new_text: new_text.into(),
        shortened: false,
    }
}

/// The conversation shows `calls`, its agent done.
pub(super) fn show_calls(
    view: &Entity<AgentView>,
    calls: Vec<ToolCall>,
    cx: &mut VisualTestContext,
) {
    let mut done = snapshot(AgentStatus::Ready);
    done.tool_calls = calls.into_iter().map(Arc::new).collect();
    show(view, done, cx);
}

pub(super) fn drawn(view: &Entity<AgentView>, key: &str, cx: &mut VisualTestContext) -> bool {
    view.read_with(cx, |view, _| view.controls.borrow().get(key).is_some())
}

pub(super) fn mark(
    view: &Entity<AgentView>,
    key: &ChangeKey,
    cx: &mut VisualTestContext,
) -> Option<Mark> {
    view.read_with(cx, |view, _| view.change_mark(key).cloned())
}

pub(super) fn key(call: &str) -> ChangeKey {
    ChangeKey::new(call, 0)
}

#[gpui::test]
fn component_a_finished_change_offers_accept_and_reject_and_a_waiting_one_doesnt(
    cx: &mut TestAppContext,
) {
    let root = tempfile::tempdir().unwrap();
    let (view, cx) = conversation_in(root.path(), cx);
    let finished = edit_call("done", "completed", change(root.path(), "a", "b"));
    let waiting = edit_call("asks", "pending", change(root.path(), "c", "d"));
    show_calls(&view, vec![finished, waiting], cx);
    assert!(drawn(&view, &control_id("accept", &key("done")), cx));
    assert!(drawn(&view, &control_id("reject", &key("done")), cx));
    assert!(!drawn(&view, &control_id("accept", &key("asks")), cx));
    assert!(!drawn(&view, &control_id("reject", &key("asks")), cx));
}

#[gpui::test]
fn component_accept_marks_only_that_change(cx: &mut TestAppContext) {
    let root = tempfile::tempdir().unwrap();
    let (view, cx) = conversation_in(root.path(), cx);
    let calls = vec![
        edit_call("one", "completed", change(root.path(), "a", "b")),
        edit_call("two", "completed", change(root.path(), "c", "d")),
    ];
    show_calls(&view, calls, cx);
    view.update(cx, |view, cx| view.accept_change(key("one"), cx));
    cx.run_until_parked();
    assert_eq!(mark(&view, &key("one"), cx), Some(Mark::Accepted));
    assert_eq!(mark(&view, &key("two"), cx), None);
    assert!(drawn(&view, &control_id("accept", &key("two")), cx));
}

#[gpui::test]
fn component_reject_asks_and_cancel_keeps_the_change(cx: &mut TestAppContext) {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("a.rs"), "b\n").unwrap();
    let (view, cx) = conversation_in(root.path(), cx);
    show_calls(
        &view,
        vec![edit_call("one", "completed", change(root.path(), "a", "b"))],
        cx,
    );
    view.update(cx, |view, cx| view.ask_reject(key("one"), cx));
    cx.run_until_parked();
    assert_eq!(mark(&view, &key("one"), cx), Some(Mark::Asking));
    assert!(drawn(&view, &control_id("undo", &key("one")), cx));
    view.update(cx, |view, cx| view.cancel_reject(&key("one"), cx));
    cx.run_until_parked();
    assert_eq!(mark(&view, &key("one"), cx), None);
    assert!(drawn(&view, &control_id("reject", &key("one")), cx));
    assert_eq!(fs::read_to_string(root.path().join("a.rs")).unwrap(), "b\n");
}

#[gpui::test]
fn component_a_shortened_change_or_one_still_worked_on_cant_be_rejected(cx: &mut TestAppContext) {
    let root = tempfile::tempdir().unwrap();
    let (view, cx) = conversation_in(root.path(), cx);
    let cut = ToolDiff {
        shortened: true,
        ..change(root.path(), "a", "long… (shortened by Orin)")
    };
    show_calls(&view, vec![edit_call("one", "completed", cut)], cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.reject_refusal(&key("one")), Some(changes::shortened()));
    });
    let mut working = snapshot(AgentStatus::Working);
    working.tool_calls = vec![Arc::new(edit_call(
        "two",
        "completed",
        change(root.path(), "a", "b"),
    ))];
    show(&view, working, cx);
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.reject_refusal(&key("two")),
            Some(changes::still_working())
        );
    });
}

#[gpui::test]
fn component_rejecting_a_whole_file_in_changes_rejects_each_of_its_changes(
    cx: &mut TestAppContext,
) {
    let root = tempfile::tempdir().unwrap();
    let (view, cx) = conversation_in(root.path(), cx);
    let calls = vec![
        edit_call("one", "completed", change(root.path(), "a", "b")),
        edit_call("two", "completed", change(root.path(), "c", "d")),
    ];
    show_calls(&view, calls, cx);
    let path = root.path().join("a.rs");
    view.update(cx, |view, cx| view.rejected_file(&path, cx));
    assert_eq!(mark(&view, &key("one"), cx), Some(Mark::Rejected));
    assert_eq!(mark(&view, &key("two"), cx), Some(Mark::Rejected));
    view.read_with(cx, |view, _| assert!(view.live_edits(&path).is_empty()));
}

#[gpui::test]
fn component_a_change_read_as_creating_the_file_waits_for_the_agent_to_finish(
    cx: &mut TestAppContext,
) {
    // An adapter reports a rewrite of a file as its creation until the write is done.
    let root = tempfile::tempdir().unwrap();
    let (view, cx) = conversation_in(root.path(), cx);
    let created = || edit_call("one", "completed", change(root.path(), "", "whole file\n"));
    // The agent works on, in a call that touches nothing yet.
    let next = ToolCall {
        id: "two".into(),
        status: "in_progress".into(),
        ..ToolCall::default()
    };
    let mut working = snapshot(AgentStatus::Working);
    working.tool_calls = vec![Arc::new(created()), Arc::new(next)];
    show(&view, working, cx);
    view.read_with(cx, |view, _| {
        assert_eq!(
            view.reject_refusal(&key("one")),
            Some(changes::still_working())
        );
    });
    show_calls(&view, vec![created()], cx);
    view.read_with(cx, |view, _| {
        assert_eq!(view.reject_refusal(&key("one")), None)
    });
}
