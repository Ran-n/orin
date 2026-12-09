// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 05:41:50.468023
//+ Revised: 	2026/11/30 05:41:50.468023
// -----------------------------------------------------------------------------

//! The slash-command menu from the keyboard: `/` opens it, Up and Down wrap, Enter and Tab pick,
//! Escape closes it and Enter then sends, and a new list keeps the highlighted name.

use super::{
    AgentView,
    component_tests::{conversation, show, snapshot},
};
use gpui::{Entity, TestAppContext, VisualTestContext};
use orin_agents::{AgentSnapshot, AgentStatus, AvailableCommand};

fn command(name: &str, hint: Option<&str>) -> AvailableCommand {
    AvailableCommand {
        name: name.into(),
        description: format!("Does {name}"),
        hint: hint.map(Into::into),
    }
}

fn offering(status: AgentStatus) -> AgentSnapshot {
    let mut state = snapshot(status);
    state.commands = vec![
        command("review", None),
        command("plan", None),
        command("web", Some("query")),
    ];
    state
}

/// Focus the message box and type `text` into it.
fn type_in(view: &Entity<AgentView>, text: &str, cx: &mut VisualTestContext) {
    let focus = view.read_with(cx, |view, cx| view.composer.read(cx).focus.clone());
    cx.update(|window, _| window.focus(&focus));
    cx.simulate_input(text);
    cx.run_until_parked();
}

fn rows(view: &Entity<AgentView>, cx: &mut VisualTestContext) -> Option<Vec<usize>> {
    view.read_with(cx, |view, cx| view.command_rows(cx))
}

fn draft(view: &Entity<AgentView>, cx: &mut VisualTestContext) -> String {
    view.read_with(cx, |view, cx| {
        view.composer.read(cx).buffer().text().to_owned()
    })
}

fn highlighted(view: &Entity<AgentView>, cx: &mut VisualTestContext) -> String {
    view.read_with(cx, |view, cx| {
        let rows = view.command_rows(cx).unwrap();
        let index = rows[view.highlighted_command(&rows)];
        view.snapshot.commands[index].name.clone()
    })
}

#[gpui::test]
fn component_slash_opens_the_menu_and_enter_picks(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show(&view, offering(AgentStatus::Ready), cx);
    type_in(&view, "/", cx);
    assert_eq!(rows(&view, cx), Some(vec![0, 1, 2]));
    type_in(&view, "we", cx);
    assert_eq!(rows(&view, cx), Some(vec![2]));
    cx.simulate_keystrokes("enter");
    assert_eq!(draft(&view, cx), "/web ", "picked, not sent");
    assert_eq!(rows(&view, cx), None, "the space closed the menu");
    let ghost = |view: &Entity<AgentView>, cx: &mut VisualTestContext| {
        view.read_with(cx, |view, cx| view.composer.read(cx).ghost.clone())
    };
    assert_eq!(ghost(&view, cx).as_deref(), Some("query"));
    type_in(&view, "rust", cx);
    assert_eq!(ghost(&view, cx), None, "the hint goes once the user types");
    assert_eq!(draft(&view, cx), "/web rust");
}

#[gpui::test]
fn component_tab_picks_and_a_click_on_the_button_lists_every_command(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show(&view, offering(AgentStatus::Ready), cx);
    type_in(&view, "fix it", cx);
    assert_eq!(rows(&view, cx), None, "plain text opens nothing");
    view.update_in(cx, |view, window, cx| view.open_commands(window, cx));
    assert_eq!(rows(&view, cx), Some(vec![0, 1, 2]));
    cx.simulate_keystrokes("down tab");
    assert_eq!(draft(&view, cx), "/plan fix it", "put before the text");
}

#[gpui::test]
fn component_escape_closes_the_menu_and_enter_then_sends(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    // While the agent works, sending queues: the queue shows what Enter sent.
    show(&view, offering(AgentStatus::Working), cx);
    type_in(&view, "/re", cx);
    assert!(rows(&view, cx).is_some());
    cx.simulate_keystrokes("escape");
    assert_eq!(rows(&view, cx), None);
    assert_eq!(draft(&view, cx), "/re", "Escape leaves the text");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    let queued: Vec<String> = view.read_with(cx, |view, _| {
        view.queue
            .messages()
            .map(|draft| draft.text.clone())
            .collect()
    });
    assert_eq!(queued, ["/re"]);
}

#[gpui::test]
fn component_up_and_down_wrap(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show(&view, offering(AgentStatus::Ready), cx);
    type_in(&view, "/", cx);
    assert_eq!(highlighted(&view, cx), "review");
    cx.simulate_keystrokes("up");
    assert_eq!(highlighted(&view, cx), "web", "up from the top wraps");
    cx.simulate_keystrokes("down");
    assert_eq!(highlighted(&view, cx), "review", "down from the end wraps");
    cx.simulate_keystrokes("down");
    assert_eq!(highlighted(&view, cx), "plan");
    assert_eq!(draft(&view, cx), "/", "the keys never reached the box");
}

#[gpui::test]
fn component_no_commands_means_no_menu(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show(&view, snapshot(AgentStatus::Ready), cx);
    type_in(&view, "/", cx);
    assert_eq!(rows(&view, cx), None);
    let button = view.read_with(cx, |view, _| {
        view.controls.borrow().contains_key("agent-commands")
    });
    assert!(!button, "no / button either");
    show(&view, offering(AgentStatus::Ready), cx);
    let button = view.read_with(cx, |view, _| {
        view.controls.borrow().contains_key("agent-commands")
    });
    assert!(button && rows(&view, cx).is_some());
}

#[gpui::test]
fn component_an_update_while_open_keeps_the_highlighted_name(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show(&view, offering(AgentStatus::Ready), cx);
    type_in(&view, "/", cx);
    cx.simulate_keystrokes("down");
    assert_eq!(highlighted(&view, cx), "plan");
    let mut updated = offering(AgentStatus::Ready);
    updated.commands.insert(0, command("init", None));
    show(&view, updated.clone(), cx);
    assert_eq!(
        highlighted(&view, cx),
        "plan",
        "the same name, in its new row"
    );
    updated.commands.retain(|command| command.name != "plan");
    show(&view, updated, cx);
    assert_eq!(highlighted(&view, cx), "init", "gone: the first row");
}
