/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 17:22:35.960931
+ Revised: 	2026/12/27 04:04:01.764511
*/

//! A conversation as a component: what it says went wrong, what its links and keys do, and which
//! buttons it offers.

use super::{AgentAction, AgentView, TextValue, status::placeholder};
use crate::test_session::session;
use gpui::{Entity, TestAppContext, VisualTestContext};
use orin_agents::{AgentMessage, AgentSnapshot, AgentStatus, MessageRole, Provider};
use orin_editor::EditorBuffer;
use orin_i18n::{Language, within};
use orin_settings::SendKey;
use std::{
    cell::RefCell,
    path::PathBuf,
    rc::Rc,
    sync::{Arc, Mutex},
};

const REFUSED: &str = "The agent is not ready for a new message.";
const DIED: &str = "The agent process ended unexpectedly.";

/// A conversation drawn in a window of its own, with a session that never becomes ready.
pub(crate) fn conversation(cx: &mut TestAppContext) -> (Entity<AgentView>, &mut VisualTestContext) {
    let session = Arc::new(Mutex::new(session()));
    cx.add_window_view(|_, cx| {
        AgentView::new(session, PathBuf::from("project"), Default::default(), cx)
    })
}

pub(crate) fn snapshot(status: AgentStatus) -> AgentSnapshot {
    let mut snapshot = AgentSnapshot::new(Provider::Claude);
    snapshot.status = status;
    snapshot
}

/// The conversation shows `snapshot`.
pub(crate) fn show(view: &Entity<AgentView>, snapshot: AgentSnapshot, cx: &mut VisualTestContext) {
    view.update(cx, |view, cx| {
        view.take_snapshot(snapshot);
        view.sync_placeholder(cx);
        cx.notify();
    });
    cx.run_until_parked();
}

#[gpui::test]
fn regression_why_a_session_ended_is_not_hidden_by_an_older_refusal(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show(&view, snapshot(AgentStatus::Working), cx);
    let mut failed = snapshot(AgentStatus::Failed);
    failed.error = Some(DIED.into());
    view.update(cx, |view, _| view.error = Some(REFUSED.into()));
    show(&view, failed, cx);
    view.update(cx, |view, _| {
        assert_eq!(view.shown_error(), Some(DIED));
        assert_eq!(view.error, None, "the session has moved on");
        view.error = Some(REFUSED.into());
        let after_a_click = view.shown_error();
        assert_eq!(after_a_click, Some(DIED));
    });
}

#[gpui::test]
fn component_a_refusal_stays_while_nothing_about_it_changes(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    let mut ready = snapshot(AgentStatus::Ready);
    ready.error = Some("The sign-in did not finish.".into());
    show(&view, ready.clone(), cx);
    view.update(cx, |view, _| view.error = Some(REFUSED.into()));
    let mut streamed = ready;
    streamed
        .messages
        .push(AgentMessage::new(MessageRole::Agent, "still here").into());
    show(&view, streamed, cx);
    view.update(cx, |view, _| {
        assert_eq!(view.shown_error(), Some(REFUSED));
    });
}

#[gpui::test]
fn regression_a_message_that_is_too_long_says_so(cx: &mut TestAppContext) {
    // Every refusal used to read "could not be sent. Check the agent's status".
    let (view, cx) = conversation(cx);
    show(&view, snapshot(AgentStatus::Ready), cx);
    let long = "x".repeat(128 * 1024 + 1);
    view.update(cx, |view, cx| {
        view.composer.update(cx, |editor, _| {
            editor.value = TextValue::Prompt(EditorBuffer::new(long.clone()));
        });
        view.send_prompt(cx);
        let error = view.error.as_deref().unwrap_or_default();
        assert!(error.contains("128 KiB"), "{error}");
        assert_eq!(view.composer.read(cx).buffer().text(), long, "kept");
    });
}

#[gpui::test]
fn regression_the_message_box_says_what_a_message_would_do(cx: &mut TestAppContext) {
    // It once promised to queue messages before Orin did; now it must say that it does.
    let (view, cx) = conversation(cx);
    for status in [
        AgentStatus::Starting,
        AgentStatus::Ready,
        AgentStatus::Working,
        AgentStatus::Cancelling,
        AgentStatus::AuthRequired,
        AgentStatus::Failed,
        AgentStatus::Stopped,
    ] {
        show(&view, snapshot(status), cx);
        let shown = view.read_with(cx, |view, cx| view.composer.read(cx).placeholder);
        assert_eq!(shown, placeholder(status, SendKey::Enter));
        let queues = super::waits_in_queue(status);
        assert_eq!(shown.to_lowercase().contains("queue"), queues, "{shown}");
    }
    let ready = placeholder(AgentStatus::Ready, SendKey::Enter);
    assert_ne!(ready, placeholder(AgentStatus::Working, SendKey::Enter));
    assert_ne!(ready, placeholder(AgentStatus::Failed, SendKey::Enter));
}

#[gpui::test]
fn component_the_message_box_follows_the_language_without_news_from_the_agent(
    cx: &mut TestAppContext,
) {
    let (view, cx) = conversation(cx);
    let read = |view: &Entity<AgentView>, cx: &mut VisualTestContext| {
        view.update(cx, |view, cx| {
            view.poll(cx);
            view.composer.read(cx).placeholder
        })
    };
    let english = read(&view, cx);
    within(Language::Galician, || {
        assert_ne!(read(&view, cx), english);
    });
    assert_eq!(read(&view, cx), english);
}

#[gpui::test]
fn regression_a_turn_being_stopped_cannot_be_stopped_again(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    let can_stop = |view: &Entity<AgentView>, cx: &mut VisualTestContext| {
        view.read_with(cx, |view, _| view.controls.borrow()["agent-cancel"].enabled)
    };
    show(&view, snapshot(AgentStatus::Working), cx);
    assert!(can_stop(&view, cx));
    show(&view, snapshot(AgentStatus::Cancelling), cx);
    assert!(!can_stop(&view, cx));
}

#[gpui::test]
fn regression_links_out_of_the_project_say_they_cannot_be_opened(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    let opened = Rc::new(RefCell::new(Vec::new()));
    let output = opened.clone();
    cx.update(|_, cx| {
        cx.subscribe(&view, move |_, action: &AgentAction, _| {
            if let AgentAction::OpenProjectFile(path) = action {
                output.borrow_mut().push(path.clone());
            }
        })
        .detach();
    });
    view.update(cx, |view, cx| view.open_link("src/main.rs:42", cx));
    cx.run_until_parked();
    assert_eq!(*opened.borrow(), [PathBuf::from("src/main.rs")]);
    view.update(cx, |view, cx| {
        assert_eq!(view.error, None);
        view.open_link("../elsewhere.md", cx);
        let error = view.error.as_deref().unwrap_or_default();
        assert!(error.contains("outside the project"), "{error}");
    });
}

#[gpui::test]
fn component_an_undo_is_noted_and_starts_the_draft(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    view.update(cx, |view, cx| {
        view.composer
            .update(cx, |editor, cx| editor.replace(0..0, "next step", cx));
        view.note_undone("src/app.rs", cx);
    });
    cx.run_until_parked();
    view.update(cx, |view, cx| {
        let draft = view.composer.read(cx).buffer().text().to_owned();
        assert_eq!(draft, "I undid your changes to src/app.rs.\nnext step");
        let noted = view.snapshot.messages.iter().any(|message| {
            message.role == MessageRole::Notice
                && message.text == "You undid the agent's changes to src/app.rs"
        });
        assert!(noted, "the conversation shows the undo");
    });
}

#[gpui::test]
fn component_an_undo_into_an_empty_draft_leaves_a_line_to_write_on(cx: &mut TestAppContext) {
    // What was typed next ran on from the line: "…to a.rs.Please".
    let (view, cx) = conversation(cx);
    view.update(cx, |view, cx| view.note_undone("a.rs", cx));
    view.update(cx, |view, cx| {
        assert_eq!(
            view.composer.read(cx).buffer().text(),
            "I undid your changes to a.rs.\n"
        );
    });
}
