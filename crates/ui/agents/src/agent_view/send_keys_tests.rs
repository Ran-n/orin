/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.931829
+ Revised: 	2026/12/02 16:35:20.931829
*/

//! Escape in the message box and the send key: Escape stops a working agent, declines the request
//! one waits on, does nothing while it is ready or with the choice off; the box and its hint follow
//! the send key Settings › Agents choose.

use super::{
    AgentView,
    component_tests::{conversation, show, snapshot},
    send_keys::send_hint,
};
use gpui::{Entity, TestAppContext, VisualTestContext};
use orin_agents::{AgentStatus, PendingPermission};
use orin_settings::{AgentChat, EscapeKey, SendKey};
use std::rc::Rc;

fn escape(view: &Entity<AgentView>, cx: &mut VisualTestContext) -> bool {
    view.update(cx, |view, cx| view.escape_pressed(cx))
}

fn with_chat(view: &Entity<AgentView>, chat: AgentChat, cx: &mut VisualTestContext) {
    view.update(cx, |view, cx| {
        view.chat_from = Rc::new(move |_| chat.clone());
        view.sync_chat(cx);
    });
}

#[gpui::test]
fn component_escape_stops_a_working_agent(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show(&view, snapshot(AgentStatus::Working), cx);
    assert!(escape(&view, cx));
}

#[gpui::test]
fn component_escape_declines_the_request_waiting(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    let mut asking = snapshot(AgentStatus::WaitingPermission);
    asking.pending_permissions = vec![PendingPermission {
        request_id: "7".into(),
        title: "Edit main.rs".into(),
        tool_call_id: "call-1".into(),
        options: Vec::new(),
    }];
    show(&view, asking, cx);
    assert!(escape(&view, cx));
}

#[gpui::test]
fn component_escape_does_nothing_while_ready_or_with_the_choice_off(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show(&view, snapshot(AgentStatus::Ready), cx);
    assert!(!escape(&view, cx), "nothing to stop");
    show(&view, snapshot(AgentStatus::Working), cx);
    let chat = AgentChat {
        escape: EscapeKey::ClosesMenus,
        ..AgentChat::default()
    };
    with_chat(&view, chat, cx);
    assert!(!escape(&view, cx), "only Stop stops");
}

#[gpui::test]
fn component_the_box_takes_the_chosen_send_key(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    let chat = AgentChat {
        send_key: SendKey::CtrlEnter,
        ..AgentChat::default()
    };
    with_chat(&view, chat, cx);
    let key = view.read_with(cx, |view, cx| view.composer.read(cx).send_key);
    assert_eq!(key, SendKey::CtrlEnter);
    assert!(send_hint(SendKey::CtrlEnter).contains("Enter for a new line"));
    assert!(send_hint(SendKey::Enter).starts_with("Enter to send"));
}
