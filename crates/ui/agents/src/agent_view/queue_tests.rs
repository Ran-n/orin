// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 00:11:24.066755
//+ Revised: 	2026/11/29 03:45:41.216904
// -----------------------------------------------------------------------------

//! The message queue as a component: Enter queues while the agent works, Send keeps its place,
//! Edit and Remove act on one message, and nothing is lost when sending is refused or the session
//! ends.

use super::{
    AgentView, TextValue,
    component_tests::{conversation, show, snapshot},
    queue::MAX_QUEUED,
};
use crate::agent_layout::queued::{NOT_SENT, PAUSED, QUEUE_MAX_HEIGHT, queue_note};
use gpui::{Entity, TestAppContext, VisualTestContext};
use orin_agents::AgentStatus;
use orin_editor::EditorBuffer;

fn write(view: &Entity<AgentView>, text: &str, cx: &mut VisualTestContext) {
    view.update(cx, |view, cx| {
        view.composer.update(cx, |editor, cx| {
            editor.value = TextValue::Prompt(EditorBuffer::new(text.to_owned()));
            cx.notify();
        });
    });
}

fn queued(view: &Entity<AgentView>, cx: &mut VisualTestContext) -> Vec<String> {
    view.read_with(cx, |view, _| {
        view.queue
            .messages()
            .map(|draft| draft.text.clone())
            .collect()
    })
}

fn draft(view: &Entity<AgentView>, cx: &mut VisualTestContext) -> String {
    view.read_with(cx, |view, cx| {
        view.composer.read(cx).buffer().text().to_owned()
    })
}

fn send(view: &Entity<AgentView>, text: &str, cx: &mut VisualTestContext) {
    write(view, text, cx);
    view.update(cx, |view, cx| view.send_prompt(cx));
    cx.run_until_parked();
}

#[gpui::test]
fn component_enter_while_working_queues_and_clears_the_box(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show(&view, snapshot(AgentStatus::Working), cx);
    write(&view, "then add tests", cx);
    let focus = view.read_with(cx, |view, cx| view.composer.read(cx).focus.clone());
    cx.update(|window, _| window.focus(&focus));
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(queued(&view, cx), ["then add tests"]);
    assert_eq!(draft(&view, cx), "");
}

#[gpui::test]
fn component_send_keeps_its_place_right_of_stop_while_the_agent_works(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show(&view, snapshot(AgentStatus::Working), cx);
    write(&view, "next", cx);
    cx.run_until_parked();
    view.read_with(cx, |view, _| {
        let controls = view.controls.borrow();
        let (send, stop) = (&controls["agent-send"], &controls["agent-cancel"]);
        assert!(send.enabled, "a message can be queued");
        assert!(stop.enabled);
        assert!(
            stop.x < send.x,
            "Send keeps the right end, where it was before the turn"
        );
    });
}

#[gpui::test]
fn component_messages_queued_in_a_turn_keep_their_order(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show(&view, snapshot(AgentStatus::WaitingPermission), cx);
    send(&view, "first", cx);
    send(&view, "second", cx);
    assert_eq!(queued(&view, cx), ["first", "second"]);
}

#[gpui::test]
fn component_stop_keeps_the_queue(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show(&view, snapshot(AgentStatus::Working), cx);
    send(&view, "keep me", cx);
    show(&view, snapshot(AgentStatus::Cancelling), cx);
    assert_eq!(queued(&view, cx), ["keep me"]);
}

#[gpui::test]
fn component_a_refused_queued_send_stays_first_and_pauses(cx: &mut TestAppContext) {
    // The test session never becomes ready, so the session refuses what the view sends.
    let (view, cx) = conversation(cx);
    show(&view, snapshot(AgentStatus::Working), cx);
    send(&view, "first", cx);
    send(&view, "second", cx);
    show(&view, snapshot(AgentStatus::Ready), cx);
    view.update(cx, |view, cx| view.send_queued(cx));
    view.read_with(cx, |view, _| {
        assert!(view.queue.is_paused());
        assert!(view.error.is_some(), "the refusal is shown");
        assert_eq!(queue_note(view.snapshot.status, &view.queue), Some(PAUSED));
    });
    assert_eq!(queued(&view, cx), ["first", "second"]);
}

#[gpui::test]
fn component_edit_puts_the_text_back_after_the_draft(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show(&view, snapshot(AgentStatus::Working), cx);
    send(&view, "fix the typo", cx);
    write(&view, "also", cx);
    view.update(cx, |view, cx| view.edit_queued(0, cx));
    assert!(queued(&view, cx).is_empty());
    assert_eq!(draft(&view, cx), "also\nfix the typo");
}

#[gpui::test]
fn component_remove_drops_one_message(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show(&view, snapshot(AgentStatus::Working), cx);
    send(&view, "a", cx);
    send(&view, "b", cx);
    view.update(cx, |view, cx| view.remove_queued(0, cx));
    assert_eq!(queued(&view, cx), ["b"]);
}

#[gpui::test]
fn component_an_ended_session_keeps_the_queue_with_its_note(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show(&view, snapshot(AgentStatus::Working), cx);
    send(&view, "unsent", cx);
    show(&view, snapshot(AgentStatus::Stopped), cx);
    assert_eq!(queued(&view, cx), ["unsent"]);
    view.read_with(cx, |view, cx| {
        assert!(view.has_draft(cx), "closing would lose the queued message");
        assert_eq!(
            queue_note(view.snapshot.status, &view.queue),
            Some(NOT_SENT)
        );
    });
}

#[gpui::test]
fn component_a_full_queue_refuses_with_its_reason(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show(&view, snapshot(AgentStatus::Working), cx);
    for index in 0..MAX_QUEUED {
        send(&view, &format!("message {index}"), cx);
    }
    send(&view, "one too many", cx);
    assert_eq!(queued(&view, cx).len(), MAX_QUEUED);
    assert_eq!(draft(&view, cx), "one too many", "kept in the box");
    view.read_with(cx, |view, _| {
        assert_eq!(view.error.as_deref(), Some(super::QUEUE_FULL));
        assert!(!view.controls.borrow()["agent-send"].enabled);
    });
}

#[gpui::test]
fn component_a_blank_draft_is_never_queued(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show(&view, snapshot(AgentStatus::Working), cx);
    send(&view, "  \n ", cx);
    assert!(queued(&view, cx).is_empty());
}

/// Where the first queued message's Edit button is drawn, once the window has been drawn.
fn first_row_top(view: &Entity<AgentView>, cx: &mut VisualTestContext) -> f32 {
    cx.run_until_parked();
    view.read_with(cx, |view, _| view.controls.borrow()["queued-edit-0"].y)
}

#[gpui::test]
fn component_a_full_queue_scrolls_instead_of_squeezing_the_conversation(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show(&view, snapshot(AgentStatus::Working), cx);
    send(&view, "message 0", cx);
    let one = first_row_top(&view, cx);
    for index in 1..MAX_QUEUED {
        send(&view, &format!("message {index}"), cx);
    }
    let full = first_row_top(&view, cx);
    assert!(
        one - full <= QUEUE_MAX_HEIGHT,
        "the queue grew {} px upwards for 19 more messages",
        one - full
    );
}
