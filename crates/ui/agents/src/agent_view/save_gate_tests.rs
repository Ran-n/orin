/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.866351
+ Revised: 	2026/12/02 16:35:20.866351
*/

//! Holding a message for the open documents' saves: a project session's message waits and the
//! window is asked to save; it goes once they are saved, and stays with the reason when one
//! couldn't be; a chat's, or one with the choice off, goes at once.

use super::{
    AgentAction, AgentView,
    component_tests::{conversation, show, snapshot},
    save_gate::SavesFirst,
};
use gpui::{Entity, TestAppContext, VisualTestContext};
use orin_agents::AgentStatus;
use orin_settings::BeforeSend;
use std::{cell::RefCell, rc::Rc};

/// A ready project session with "hi" in its box, and the save requests it makes.
fn ready(
    cx: &mut TestAppContext,
) -> (
    Entity<AgentView>,
    Rc<RefCell<usize>>,
    &mut VisualTestContext,
) {
    let (view, cx) = conversation(cx);
    show(&view, snapshot(AgentStatus::Ready), cx);
    let asked = Rc::new(RefCell::new(0));
    let seen = asked.clone();
    cx.update(|_, cx| {
        cx.subscribe(&view, move |_, action: &AgentAction, _| {
            if matches!(action, AgentAction::SaveBeforeSend) {
                *seen.borrow_mut() += 1;
            }
        })
        .detach();
    });
    view.update(cx, |view, cx| {
        view.sending.saves_first = SavesFirst::Yes;
        view.composer
            .update(cx, |box_, cx| box_.replace(0..0, "hi", cx));
    });
    (view, asked, cx)
}

#[gpui::test]
fn component_a_message_waits_for_the_saves_then_goes(cx: &mut TestAppContext) {
    let (view, asked, cx) = ready(cx);
    view.update(cx, |view, cx| view.send_prompt(cx));
    cx.run_until_parked();
    assert_eq!(*asked.borrow(), 1, "the window is asked to save");
    assert!(view.read_with(cx, |view, _| view.holds_message()));
    view.update(cx, |view, cx| view.send_prompt(cx));
    cx.run_until_parked();
    assert_eq!(
        *asked.borrow(),
        1,
        "a second Send while held asks nothing more"
    );
    view.update(cx, |view, cx| view.saves_done(cx));
    assert!(
        !view.read_with(cx, |view, _| view.holds_message()),
        "it went"
    );
}

#[gpui::test]
fn component_a_failed_save_keeps_the_message_with_why(cx: &mut TestAppContext) {
    let (view, _, cx) = ready(cx);
    view.update(cx, |view, cx| {
        view.send_prompt(cx);
        view.saves_failed("a.rs changed on disk: save or reload it, then send", cx);
    });
    view.read_with(cx, |view, cx| {
        assert!(!view.holds_message());
        assert!(
            view.error
                .as_deref()
                .is_some_and(|why| why.contains("changed on disk"))
        );
        assert_eq!(
            view.composer.read(cx).buffer().text(),
            "hi",
            "the draft stays"
        );
    });
}

#[gpui::test]
fn component_with_the_choice_off_or_in_a_chat_nothing_waits(cx: &mut TestAppContext) {
    let (view, asked, cx) = ready(cx);
    view.update(cx, |view, cx| {
        let mut chat = view.chat.clone();
        chat.before_send = BeforeSend::SendAtOnce;
        view.chat_from = std::rc::Rc::new(move |_| chat.clone());
        view.send_prompt(cx);
    });
    cx.run_until_parked();
    assert_eq!(*asked.borrow(), 0, "the choice is off");
    view.update(cx, |view, cx| {
        view.chat_from = crate::agent_view::send_keys::default_chat();
        // A chat's session: it has no project documents.
        view.sending.saves_first = SavesFirst::No;
        view.composer
            .update(cx, |box_, cx| box_.replace(0..0, "again", cx));
        view.send_prompt(cx);
    });
    cx.run_until_parked();
    assert_eq!(*asked.borrow(), 0, "a chat's message never waits");
}
