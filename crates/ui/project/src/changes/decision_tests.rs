/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 01:24:47.546939
+ Revised: 	2026/12/02 16:35:29.777049
*/

//! Accept and Reject in Changes: what each offers when, the question Reject asks, and what a
//! refused or failed decision says.

use super::{
    ChangesEvent, Tracking,
    decision::{Decision, refused_text, unsaved_text},
    tests::{agent, changed, view},
};
use crate::events::Decided;
use gpui::TestAppContext;
use orin_project::{ProjectError, Reversed, RevertError};
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    rc::Rc,
};

/// The events the view emits, as it emits them.
fn recorded(
    view: &gpui::Entity<super::ChangesView>,
    cx: &mut TestAppContext,
) -> Rc<RefCell<Vec<ChangesEvent>>> {
    let events = Rc::new(RefCell::new(Vec::new()));
    let kept = events.clone();
    cx.update(|cx| {
        cx.subscribe(view, move |_, event: &ChangesEvent, _| {
            kept.borrow_mut().push(event.clone())
        })
        .detach();
    });
    events
}

#[gpui::test]
fn component_a_file_without_reported_edits_cant_be_rejected(cx: &mut TestAppContext) {
    let view = view(cx);
    let session = view.entity_id();
    view.update(cx, |view, cx| {
        let mut selected = agent(session, &["a.rs", "b.rs"]);
        selected.revertible = vec![PathBuf::from("a.rs")];
        view.set_agent(Some(selected), cx);
        let agent = view.agent.as_ref().unwrap();
        assert!(agent.revertible.contains(&changed("a.rs").reported));
        assert!(!agent.revertible.contains(&changed("b.rs").reported));
    });
}

#[gpui::test]
fn component_a_file_the_agent_is_working_on_cant_be_decided(cx: &mut TestAppContext) {
    let view = view(cx);
    let session = view.entity_id();
    view.update(cx, |view, cx| {
        let mut selected = agent(session, &["a.rs", "b.rs"]);
        selected.working = vec![PathBuf::from("a.rs")];
        view.set_agent(Some(selected), cx);
        assert!(view.decidable(&changed("a.rs"), cx).is_err());
        assert!(view.decidable(&changed("b.rs"), cx).is_ok());
    });
}

#[gpui::test]
fn component_an_accepted_file_reads_accepted(cx: &mut TestAppContext) {
    let view = view(cx);
    let session = view.entity_id();
    view.update(cx, |view, cx| {
        let mut selected = agent(session, &["a.rs", "b.rs"]);
        selected.reviewed = vec![PathBuf::from("a.rs")];
        view.set_agent(Some(selected), cx);
        assert!(view.accepted(&changed("a.rs")));
        assert!(!view.accepted(&changed("b.rs")));
    });
}

#[gpui::test]
fn component_accepting_outside_git_only_marks_it_reviewed(cx: &mut TestAppContext) {
    let view = view(cx);
    let session = view.entity_id();
    let events = recorded(&view, cx);
    view.update(cx, |view, cx| {
        view.set_agent(Some(agent(session, &["a.rs"])), cx);
        assert_eq!(view.tracking(), Tracking::Untracked);
        view.accept(changed("a.rs"), cx);
    });
    cx.run_until_parked();
    let events = events.borrow();
    assert!(
        events.iter().any(|event| matches!(event, ChangesEvent::Accepted { reported, .. } if reported == Path::new("a.rs"))),
        "{events:?}"
    );
}

#[gpui::test]
fn component_reject_asks_first_and_cancel_puts_the_bar_back(cx: &mut TestAppContext) {
    let view = view(cx);
    let session = view.entity_id();
    view.update(cx, |view, cx| {
        view.set_agent(Some(agent(session, &["a.rs"])), cx);
        view.decision = Decision::Asking;
        let line = view.decision_line(&changed("a.rs"));
        assert!(line.is_some(), "the question is shown");
        view.decision = Decision::Idle;
        assert!(view.decision_line(&changed("a.rs")).is_none());
    });
}

#[gpui::test]
fn component_confirming_asks_the_window_for_the_edits(cx: &mut TestAppContext) {
    let view = view(cx);
    let session = view.entity_id();
    let events = recorded(&view, cx);
    view.update(cx, |view, cx| {
        view.set_agent(Some(agent(session, &["a.rs"])), cx);
        view.ask_undo(changed("a.rs"), cx);
        assert_eq!(
            view.decision,
            Decision::Busy,
            "nothing else is decided meanwhile"
        );
    });
    cx.run_until_parked();
    assert!(matches!(
        events.borrow().as_slice(),
        [ChangesEvent::Undo(target)] if target.file.path == Path::new("a.rs")
    ));
}

#[gpui::test]
fn component_an_unsaved_tab_blocks_the_undo_with_its_note(cx: &mut TestAppContext) {
    let view = view(cx);
    let session = view.entity_id();
    view.update(cx, |view, cx| {
        view.set_agent(Some(agent(session, &["src/app.rs"])), cx);
        view.ask_undo(changed("src/app.rs"), cx);
        view.refuse(unsaved_text(Path::new("src/app.rs")), cx);
        assert_eq!(
            view.decision,
            Decision::Note("Save or reload src/app.rs first".into())
        );
    });
}

#[gpui::test]
fn component_a_refused_undo_says_to_edit_by_hand(cx: &mut TestAppContext) {
    let view = view(cx);
    let session = view.entity_id();
    let events = recorded(&view, cx);
    view.update(cx, |view, cx| {
        view.set_agent(Some(agent(session, &["src/app.rs"])), cx);
        let file = changed("src/app.rs");
        view.pending = Some(super::AgentFile { session, file });
        view.decided(Decided::Undone(Err(RevertError::NotFound)), cx);
        let expected = refused_text(Path::new("src/app.rs"));
        assert_eq!(view.decision, Decision::Note(expected.clone()));
        assert!(expected.starts_with("Can't undo: src/app.rs changed after the agent's edit"));
    });
    cx.run_until_parked();
    assert!(
        events.borrow().is_empty(),
        "nothing is told of an undo that didn't happen"
    );
}

#[gpui::test]
fn component_a_finished_undo_is_told_to_the_window(cx: &mut TestAppContext) {
    let view = view(cx);
    let session = view.entity_id();
    let events = recorded(&view, cx);
    view.update(cx, |view, cx| {
        view.set_agent(Some(agent(session, &["src/app.rs"])), cx);
        view.pending = Some(super::AgentFile {
            session,
            file: changed("src/app.rs"),
        });
        view.decided(Decided::Undone(Ok(Reversed::Text(String::new()))), cx);
        assert_eq!(view.decision, Decision::Idle);
    });
    cx.run_until_parked();
    assert!(matches!(
        events.borrow().as_slice(),
        [ChangesEvent::Undone { path, .. }] if path == Path::new("src/app.rs")
    ));
}

#[gpui::test]
fn component_a_failed_stage_says_why(cx: &mut TestAppContext) {
    let view = view(cx);
    let session = view.entity_id();
    view.update(cx, |view, cx| {
        view.set_agent(Some(agent(session, &["a.rs"])), cx);
        view.pending = Some(super::AgentFile {
            session,
            file: changed("a.rs"),
        });
        view.decided(
            Decided::Staged(Err(ProjectError::Git("index.lock exists".into()))),
            cx,
        );
        assert!(matches!(view.decision, Decision::Note(_)));
    });
}

#[gpui::test]
fn component_choosing_another_file_forgets_the_question(cx: &mut TestAppContext) {
    let view = view(cx);
    let session = view.entity_id();
    view.update(cx, |view, cx| {
        view.set_agent(Some(agent(session, &["a.rs", "b.rs"])), cx);
        view.decision = Decision::Asking;
        view.choose(PathBuf::from("b.rs"), cx);
        assert_eq!(view.decision, Decision::Idle);
    });
}
