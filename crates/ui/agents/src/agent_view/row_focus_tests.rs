/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.798853
+ Revised: 	2026/12/10 00:39:13.583836
*/

//! The keyboard on the conversation's rows: Go to the last message rings the last row, Up moves
//! the ring, Ctrl+C copies a reply's Markdown source, Enter opens a fold, and Escape gives the
//! keyboard back to the message box.

use super::{
    AgentView,
    component_tests::{conversation, show, snapshot},
};
use gpui::{Entity, TestAppContext, VisualTestContext};
use orin_agents::{AgentMessage, AgentStatus, MessageRole};
use std::sync::Arc;

const REPLY: &str = "Done: **fixed** the `login` page.";

/// A conversation of a message, reasoning and a reply.
fn exchange(cx: &mut TestAppContext) -> (Entity<AgentView>, &mut VisualTestContext) {
    let (view, cx) = conversation(cx);
    let mut said = snapshot(AgentStatus::Ready);
    said.messages = vec![
        AgentMessage::new(MessageRole::User, "fix it"),
        AgentMessage::new(MessageRole::Thought, "weighing it"),
        AgentMessage::new(MessageRole::Agent, REPLY),
    ]
    .into_iter()
    .map(Arc::new)
    .collect();
    show(&view, said, cx);
    (view, cx)
}

fn ringed(view: &Entity<AgentView>, cx: &mut VisualTestContext) -> Option<usize> {
    cx.update(|window, cx| view.read(cx).ringed_row(window))
}

fn last_row(view: &Entity<AgentView>, cx: &mut VisualTestContext) {
    let found = view.update_in(cx, |view, window, cx| view.focus_last_row(window, cx));
    assert!(found, "a row to go to");
    cx.run_until_parked();
}

#[gpui::test]
fn component_go_to_the_last_message_rings_the_reply_and_up_moves(cx: &mut TestAppContext) {
    let (view, cx) = exchange(cx);
    let rows = view.read_with(cx, |view, _| view.rows.len());
    last_row(&view, cx);
    assert_eq!(ringed(&view, cx), Some(rows - 1), "the reply's last block");
    cx.simulate_keystrokes("up");
    assert!(ringed(&view, cx).is_some_and(|row| row < rows - 1));
}

#[gpui::test]
fn component_ctrl_c_copies_the_replys_source(cx: &mut TestAppContext) {
    let (view, cx) = exchange(cx);
    last_row(&view, cx);
    // The platform's own copy key: Cmd+C on macOS.
    let copy = if cfg!(target_os = "macos") {
        "cmd-c"
    } else {
        "ctrl-c"
    };
    cx.simulate_keystrokes(copy);
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some(REPLY));
}

#[gpui::test]
fn component_enter_opens_the_reasoning_on_its_row(cx: &mut TestAppContext) {
    let (view, cx) = exchange(cx);
    last_row(&view, cx);
    cx.simulate_keystrokes("up");
    cx.simulate_keystrokes("enter");
    let open = view.read_with(cx, |view, _| view.open.contains("thought-1"));
    assert!(open);
}

#[gpui::test]
fn component_escape_gives_the_keyboard_back_to_the_box(cx: &mut TestAppContext) {
    let (view, cx) = exchange(cx);
    last_row(&view, cx);
    cx.simulate_keystrokes("escape");
    assert_eq!(ringed(&view, cx), None);
    let in_box = cx.update(|window, cx| view.read(cx).composer.read(cx).focus.is_focused(window));
    assert!(in_box);
}

#[gpui::test]
fn component_nothing_said_has_no_row_to_go_to(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show(&view, snapshot(AgentStatus::Ready), cx);
    let found = view.update_in(cx, |view, window, cx| view.focus_last_row(window, cx));
    assert!(!found);
}
