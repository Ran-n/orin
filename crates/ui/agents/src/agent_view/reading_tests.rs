/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.736272
+ Revised: 	2026/12/02 16:35:20.736272
*/

//! Reading a long conversation: a message sent while scrolled up brings the conversation to its
//! end (unless Settings › Agents say to stay), a message whose reply is being read stays pinned at
//! the top, a click on it scrolling back to it, and the focus view keeps the same message in view
//! and opens a turn's steps on a click.

use super::{
    AgentView,
    component_tests::{conversation, show, snapshot},
};
use crate::agent_layout::pinned::PINNED_ID;
use crate::agent_layout::rows::Row;
use gpui::{Entity, ListOffset, Modifiers, TestAppContext, VisualTestContext, point, px, size};
use orin_agents::{AgentMessage, AgentSnapshot, AgentStatus, MessageRole, ToolCall};
use orin_settings::{ConversationView, PinPrompt, SendScroll};
use std::sync::Arc;

/// Two exchanges, the second reply long enough to scroll through.
fn long_exchange() -> AgentSnapshot {
    let long = (1..=60)
        .map(|line| format!("Line {line} of the answer."))
        .collect::<Vec<_>>()
        .join("\n\n");
    let mut said = snapshot(AgentStatus::Ready);
    said.messages = vec![
        AgentMessage::new(MessageRole::User, "first question"),
        AgentMessage::new(MessageRole::Agent, "short answer"),
        AgentMessage::new(MessageRole::User, "second question"),
        AgentMessage::new(MessageRole::Agent, long),
    ]
    .into_iter()
    .map(Arc::new)
    .collect();
    said
}

fn draw(view: &Entity<AgentView>, cx: &mut VisualTestContext) {
    let view = view.clone();
    cx.draw(
        point(px(0.), px(0.)),
        size(px(600.), px(400.)),
        move |_, _| view,
    );
}

fn scroll_to(view: &Entity<AgentView>, row: usize, cx: &mut VisualTestContext) {
    view.update(cx, |view, _| {
        view.list.scroll_to(ListOffset {
            item_ix: row,
            offset_in_item: px(0.),
        })
    });
    draw(view, cx);
}

fn top(view: &Entity<AgentView>, cx: &mut VisualTestContext) -> usize {
    view.read_with(cx, |view, _| view.list.logical_scroll_top().item_ix)
}

#[gpui::test]
fn component_sending_while_scrolled_up_shows_the_end(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show(&view, long_exchange(), cx);
    scroll_to(&view, 0, cx);
    view.update(cx, |view, _| view.after_sending());
    draw(&view, cx);
    assert!(top(&view, cx) > 0, "the end is shown");
}

#[gpui::test]
fn component_with_the_choice_off_sending_stays_put(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show(&view, long_exchange(), cx);
    scroll_to(&view, 0, cx);
    view.update(cx, |view, _| {
        view.chat.on_send = SendScroll::Stay;
        view.after_sending();
    });
    draw(&view, cx);
    assert_eq!(top(&view, cx), 0);
}

#[gpui::test]
fn component_a_long_reply_pins_its_message_and_a_click_goes_back(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show(&view, long_exchange(), cx);
    let reply = view.read_with(cx, |view, _| view.rows.len() - 1);
    scroll_to(&view, reply, cx);
    draw(&view, cx);
    let pinned = view.read_with(cx, |view, _| view.pinned_now());
    assert_eq!(pinned, Some(2), "the second question");
    let pin = view.read_with(cx, |view, _| view.controls.borrow()[PINNED_ID].clone());
    let middle = point(px(pin.x + pin.width / 2.), px(pin.y + pin.height / 2.));
    cx.simulate_click(middle, Modifiers::default());
    draw(&view, cx);
    assert_eq!(top(&view, cx), 2, "back at the message");
}

#[gpui::test]
fn component_with_pinning_off_nothing_is_pinned(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show(&view, long_exchange(), cx);
    view.update(cx, |view, _| view.chat.pin_prompt = PinPrompt::Off);
    let reply = view.read_with(cx, |view, _| view.rows.len() - 1);
    scroll_to(&view, reply, cx);
    assert_eq!(view.read_with(cx, |view, _| view.pinned_now()), None);
}

/// The long exchange, with two calls made before the second reply.
fn with_steps() -> AgentSnapshot {
    let mut said = long_exchange();
    said.tool_calls = ["one", "two"]
        .map(|id| {
            Arc::new(ToolCall {
                id: id.into(),
                title: format!("Run {id}"),
                kind: "execute".into(),
                status: "completed".into(),
                after_message: 3,
                ..ToolCall::default()
            })
        })
        .to_vec();
    said
}

fn focus(view: &Entity<AgentView>, cx: &mut VisualTestContext) {
    view.update(cx, |view, _| {
        view.chat.conversation_view = ConversationView::Focus;
        view.reshape_rows();
    });
    draw(view, cx);
}

#[gpui::test]
fn component_the_focus_view_keeps_the_same_message_at_the_top(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show(&view, with_steps(), cx);
    let second = view.read_with(cx, |view, _| {
        view.rows
            .iter()
            .position(|row| *row == Row::User(2))
            .expect("the second question")
    });
    scroll_to(&view, second, cx);
    focus(&view, cx);
    let at_top = view.read_with(cx, |view, _| {
        view.rows[view.list.logical_scroll_top().item_ix].clone()
    });
    assert_eq!(at_top, Row::User(2));
}

#[gpui::test]
fn component_a_turns_steps_fold_into_a_line_a_click_opens(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show(&view, with_steps(), cx);
    focus(&view, cx);
    let steps = |view: &Entity<AgentView>, cx: &mut VisualTestContext| {
        view.read_with(cx, |view, _| {
            view.rows
                .iter()
                .filter(|row| matches!(row, Row::Tools { .. }))
                .count()
        })
    };
    let line = view.read_with(cx, |view, _| {
        view.rows.contains(&Row::Steps { turn: 2, count: 2 })
    });
    assert!(line, "one line for the turn's two calls");
    assert_eq!(steps(&view, cx), 0, "the calls are folded");
    view.update(cx, |view, cx| view.toggle_open("steps-2", cx));
    assert_eq!(steps(&view, cx), 2, "opened under the line");
}
