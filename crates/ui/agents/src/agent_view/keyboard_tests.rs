// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:46.362112
//+ Revised: 	2026/11/29 18:34:14.413743
// -----------------------------------------------------------------------------

//! A conversation from the keyboard: its folded lines, the links of a reply, and the ring.

use super::{
    AgentAction, AgentView,
    component_tests::{conversation, show, snapshot},
};
use gpui::{Entity, TestAppContext, VisualTestContext};
use orin_agents::{AgentMessage, AgentStatus, MessageRole};
use std::sync::Arc;
use std::{cell::RefCell, path::PathBuf, rc::Rc};

#[gpui::test]
fn regression_folded_reasoning_opens_from_the_keyboard(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    let mut thinking = snapshot(AgentStatus::Ready);
    thinking.messages = vec![
        AgentMessage::new(MessageRole::User, "fix it"),
        AgentMessage::new(MessageRole::Thought, "weighing it"),
    ]
    .into_iter()
    .map(Arc::new)
    .collect();
    show(&view, thinking, cx);
    cx.update(|window, _| window.focus_next());
    cx.simulate_keystrokes("enter");
    let open = |view: &Entity<AgentView>, cx: &mut VisualTestContext| {
        view.read_with(cx, |view, _| view.open.contains("thought-1"))
    };
    assert!(open(&view, cx));
    cx.simulate_keystrokes("space");
    assert!(!open(&view, cx));
}

#[gpui::test]
fn component_every_link_of_a_reply_opens_from_the_keyboard(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    let mut replied = snapshot(AgentStatus::Ready);
    let reply = "See [a](a.rs) and [b](b.rs).

- [c](c.rs)
";
    replied.messages = vec![AgentMessage::new(MessageRole::Agent, reply)]
        .into_iter()
        .map(Arc::new)
        .collect();
    show(&view, replied, cx);
    let opened = Rc::new(RefCell::new(Vec::new()));
    let seen = opened.clone();
    cx.update(|_, cx| {
        cx.subscribe(&view, move |_, action: &AgentAction, _| {
            if let AgentAction::OpenProjectFile(path) = action {
                seen.borrow_mut().push(path.clone());
            }
        })
        .detach()
    });
    for _ in 0..3 {
        cx.update(|window, _| window.focus_next());
        cx.run_until_parked();
        cx.simulate_keystrokes("enter");
    }
    assert_eq!(
        *opened.borrow(),
        ["a.rs", "b.rs", "c.rs"].map(PathBuf::from)
    );
}

#[gpui::test]
fn component_the_ring_does_not_move_the_line_it_surrounds(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    let mut thinking = snapshot(AgentStatus::Ready);
    thinking.messages = vec![AgentMessage::new(MessageRole::Thought, "weighing it")]
        .into_iter()
        .map(Arc::new)
        .collect();
    show(&view, thinking, cx);
    let place = |view: &Entity<AgentView>, cx: &mut VisualTestContext| {
        view.read_with(cx, |view, _| {
            let bounds = view.controls.borrow()["thought-0"].clone();
            (bounds.x, bounds.y, bounds.height)
        })
    };
    let before = place(&view, cx);
    cx.update(|window, _| window.focus_next());
    cx.run_until_parked();
    assert_eq!(place(&view, cx), before);
}
