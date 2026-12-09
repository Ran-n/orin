/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.626388
+ Revised: 	2026/12/02 16:35:20.626388
*/

//! Renaming a session in place: the field holds the current name, typing then Enter names the
//! row and the session (so a reopen keeps it), Escape keeps the old name, a blank name goes back to
//! the automatic one, and the order of names: the user's, the agent's, the first message.

use super::{
    AgentList,
    rename::typed_name,
    session_tests::{Background, empty_list, shared, start},
};
use crate::shell_data::RenameSpot;
use gpui::{Entity, TestAppContext, VisualTestContext};
use orin_agents::{AgentMessage, MessageRole, TASK_TITLE_LENGTH};
use std::sync::Arc;

/// A window with one session whose first message is "look at this".
fn one_session(cx: &mut TestAppContext) -> (Entity<AgentList>, &mut VisualTestContext) {
    let shared = shared(Background::Working, cx);
    let (list, cx) = cx.add_window_view(|_, _| empty_list(&shared));
    list.update(cx, |list, cx| {
        start(list, 1, cx);
        list.agents[0].view.update(cx, |view, _| {
            let said = AgentMessage::new(MessageRole::User, "look at this");
            view.snapshot.messages = vec![Arc::new(said)];
        });
        cx.notify();
    });
    cx.run_until_parked();
    (list, cx)
}

fn rename(list: &Entity<AgentList>, cx: &mut VisualTestContext) {
    list.update_in(cx, |list, window, cx| {
        list.start_rename((0, RenameSpot::Row), window, cx)
    });
    cx.run_until_parked();
}

/// The title the row shows, and the name the session keeps.
fn names(list: &Entity<AgentList>, cx: &mut VisualTestContext) -> (Option<String>, Option<String>) {
    list.read_with(cx, |list, cx| {
        let tab = &list.agents[0];
        let shown = tab.view.read(cx).snapshot.task_title();
        let kept = tab.session.lock().unwrap().snapshot().title.clone();
        (shown, kept)
    })
}

#[test]
fn unit_a_typed_name_is_trimmed_cut_and_blank_is_none() {
    assert_eq!(typed_name("  Fix login  "), Some("Fix login".to_owned()));
    assert_eq!(typed_name("   "), None);
    let long = "x".repeat(TASK_TITLE_LENGTH + 20);
    assert_eq!(
        typed_name(&long).unwrap().chars().count(),
        TASK_TITLE_LENGTH
    );
}

#[gpui::test]
fn component_the_field_holds_the_current_name_selected(cx: &mut TestAppContext) {
    let (list, cx) = one_session(cx);
    rename(&list, cx);
    let field = list
        .read_with(cx, |list, _| list.rename_field(0, RenameSpot::Row))
        .expect("the row is a field");
    field.read_with(cx, |field, _| {
        assert_eq!(field.buffer().text(), "look at this");
        assert_eq!(field.buffer().selection(), 0.."look at this".len());
    });
    let in_tab = list.read_with(cx, |list, _| list.rename_field(0, RenameSpot::Tab));
    assert!(in_tab.is_none(), "only where the menu was opened");
}

#[gpui::test]
fn component_typing_then_enter_names_the_session(cx: &mut TestAppContext) {
    let (list, cx) = one_session(cx);
    rename(&list, cx);
    cx.simulate_input("Fix the login page");
    cx.simulate_keystrokes("enter");
    let name = Some("Fix the login page".to_owned());
    assert_eq!(names(&list, cx), (name.clone(), name));
    let gone = list.read_with(cx, |list, _| list.rename_field(0, RenameSpot::Row));
    assert!(gone.is_none(), "the field is left");
}

#[gpui::test]
fn component_escape_keeps_the_old_name(cx: &mut TestAppContext) {
    let (list, cx) = one_session(cx);
    rename(&list, cx);
    cx.simulate_input("Something else");
    cx.simulate_keystrokes("escape");
    assert_eq!(names(&list, cx), (Some("look at this".to_owned()), None));
    let gone = list.read_with(cx, |list, _| list.rename_field(0, RenameSpot::Row));
    assert!(gone.is_none());
}

#[gpui::test]
fn component_a_blank_name_goes_back_to_the_automatic_one(cx: &mut TestAppContext) {
    let (list, cx) = one_session(cx);
    rename(&list, cx);
    cx.simulate_input("Named");
    cx.simulate_keystrokes("enter");
    rename(&list, cx);
    cx.simulate_keystrokes("backspace enter");
    assert_eq!(names(&list, cx), (Some("look at this".to_owned()), None));
}

#[gpui::test]
fn component_the_users_name_comes_before_the_agents_title(cx: &mut TestAppContext) {
    let (list, cx) = one_session(cx);
    list.update(cx, |list, cx| {
        list.agents[0].view.update(cx, |view, _| {
            view.snapshot.agent_title = Some("Agent's title".into())
        })
    });
    assert_eq!(names(&list, cx).0.as_deref(), Some("Agent's title"));
    rename(&list, cx);
    cx.simulate_input("Mine");
    cx.simulate_keystrokes("enter");
    assert_eq!(names(&list, cx).0.as_deref(), Some("Mine"));
}
