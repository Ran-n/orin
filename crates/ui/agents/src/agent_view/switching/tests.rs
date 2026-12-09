/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 03:18:52.107854
+ Revised: 	2026/12/02 16:35:29.387309
*/

//! The conversation while it moves to another engine: what is written waits in the queue, the
//! message box says where it is going, a failure shows its reason with Retry, and once ready the
//! new session takes the old one's place.

use super::{Switch, SwitchTarget};
use crate::{
    agent_layout::switch_marks::RETRY_SWITCH,
    agent_view::{
        AgentView, TextValue,
        component_tests::{conversation, show, snapshot},
    },
    test_session::session,
};
use gpui::{Entity, TestAppContext, VisualTestContext};
use orin_agents::{AgentStatus, Provider};
use orin_editor::EditorBuffer;
use std::sync::{Arc, Mutex};

fn gpt() -> SwitchTarget {
    SwitchTarget {
        engine: Provider::Codex,
        option: "model".into(),
        value: "gpt".into(),
        model_name: "GPT-5".into(),
    }
}

fn moving(cx: &mut TestAppContext) -> (Entity<AgentView>, &mut VisualTestContext) {
    let (view, cx) = conversation(cx);
    show(&view, snapshot(AgentStatus::Ready), cx);
    view.update(cx, |view, cx| view.begin_switch(gpt(), cx));
    cx.run_until_parked();
    (view, cx)
}

#[gpui::test]
fn component_what_is_written_while_moving_waits_in_the_queue(cx: &mut TestAppContext) {
    let (view, cx) = moving(cx);
    view.update(cx, |view, cx| {
        view.composer.update(cx, |editor, cx| {
            editor.value = TextValue::Prompt(EditorBuffer::new("and the docs".into()));
            cx.notify();
        });
        view.send_prompt(cx);
    });
    cx.run_until_parked();
    view.read_with(cx, |view, _| {
        let queued: Vec<_> = view
            .queue
            .messages()
            .map(|draft| draft.text.clone())
            .collect();
        assert_eq!(
            queued,
            ["and the docs"],
            "it goes to the new engine once ready"
        );
        assert_eq!(view.switching_to(), Some(&gpt()));
    });
    let placeholder = view.read_with(cx, |view, cx| view.composer.read(cx).placeholder);
    assert_eq!(placeholder, crate::agent_view::status::DRAFT_PLACEHOLDER);
}

#[gpui::test]
fn component_a_failed_switch_shows_why_with_retry(cx: &mut TestAppContext) {
    let (view, cx) = moving(cx);
    let actions = Arc::new(Mutex::new(Vec::new()));
    let seen = actions.clone();
    cx.update(|_, cx| {
        cx.subscribe(&view, move |_, action, _| {
            if let super::AgentAction::RetrySwitch(target) = action {
                seen.lock().unwrap().push(target.clone());
            }
        })
        .detach();
    });
    view.update(cx, |view, cx| {
        view.switch_failed("Codex isn't signed in.".into(), cx)
    });
    cx.run_until_parked();
    view.read_with(cx, |view, _| {
        assert_eq!(view.switch_failure(), Some("Codex isn't signed in."));
        assert!(
            view.controls.borrow().contains_key(RETRY_SWITCH),
            "Retry is drawn"
        );
    });
    view.update(cx, |view, cx| view.retry_switch(cx));
    cx.run_until_parked();
    assert_eq!(
        *actions.lock().unwrap(),
        [gpt()],
        "Retry asks for the same model"
    );
    view.read_with(cx, |view, _| assert_eq!(view.switch, Switch::Idle));
}

#[gpui::test]
fn component_once_ready_the_new_session_takes_the_old_ones_place(cx: &mut TestAppContext) {
    let (view, cx) = moving(cx);
    let new = Arc::new(Mutex::new(session()));
    view.update(cx, |view, cx| view.switch_done(new.clone(), cx));
    cx.run_until_parked();
    view.read_with(cx, |view, _| {
        assert!(Arc::ptr_eq(&view.session, &new));
        assert_eq!(view.switching_to(), None);
        assert_eq!(view.switch_failure(), None);
    });
}
