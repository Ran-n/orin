// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 06:40:50.278427
//+ Revised: 	2026/11/29 18:34:14.471820
// -----------------------------------------------------------------------------

//! Tool calls in a drawn conversation, as the extension for VS Code draws them: finished reads in
//! a row share one line, a command and a change are drawn open and a read folded, and the keyboard
//! opens a run, a call and a long output.

use super::{
    AgentView,
    component_tests::{conversation, show, snapshot},
};
use gpui::{
    Entity, Modifiers, MouseButton, MouseDownEvent, TestAppContext, VisualTestContext, point, px,
};
use orin_agents::{AgentMessage, AgentStatus, MessageRole, PendingPermission, ToolCall};
use std::sync::Arc;

fn call(id: &str, output: &str) -> ToolCall {
    ToolCall {
        id: id.to_owned(),
        title: format!("cat {id}"),
        kind: "read".to_owned(),
        status: "completed".to_owned(),
        content: vec![output.to_owned()],
        after_message: 1,
        ..ToolCall::default()
    }
}

/// The conversation shows `calls` after the user's message, with a permission asked for `waiting`.
fn show_calls(
    view: &Entity<AgentView>,
    calls: Vec<ToolCall>,
    waiting: Option<&str>,
    cx: &mut VisualTestContext,
) {
    let mut calling = snapshot(AgentStatus::Working);
    calling.messages = vec![AgentMessage::new(MessageRole::User, "look")]
        .into_iter()
        .map(Arc::new)
        .collect();
    calling.tool_calls = calls.into_iter().map(Arc::new).collect();
    calling.pending_permissions = waiting
        .map(|id| PendingPermission {
            request_id: "request".to_owned(),
            title: "Read it".to_owned(),
            tool_call_id: id.to_owned(),
            options: Vec::new(),
        })
        .into_iter()
        .collect();
    show(view, calling, cx);
}

/// Press the first control the keyboard reaches, which is the first line of the conversation.
fn press_first(cx: &mut VisualTestContext) {
    cx.update(|window, _| window.focus_next());
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
}

/// The height control `key` was last drawn with.
fn height(view: &Entity<AgentView>, key: &str, cx: &mut VisualTestContext) -> Option<f64> {
    view.read_with(cx, |view, _| {
        let controls = view.controls.borrow();
        controls.get(key).map(|bounds| f64::from(bounds.height))
    })
}

fn drawn(view: &Entity<AgentView>, key: &str, cx: &mut VisualTestContext) -> bool {
    height(view, key, cx).is_some()
}

#[gpui::test]
fn component_finished_reads_share_one_line_until_it_is_opened(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show_calls(&view, vec![call("a", "one"), call("b", "two")], None, cx);
    assert!(drawn(&view, "tool-reads-a", cx));
    assert!(!drawn(&view, "tool-a", cx), "folded into the run's line");
    press_first(cx);
    assert!(drawn(&view, "tool-a", cx) && drawn(&view, "tool-b", cx));
    assert!(!drawn(&view, "tool-out-a", cx), "a call has its own fold");
}

#[gpui::test]
fn component_a_single_call_is_its_own_line_and_opens_to_its_output(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show_calls(&view, vec![call("a", "one")], None, cx);
    assert!(drawn(&view, "tool-a", cx));
    assert!(!drawn(&view, "tool-reads-a", cx) && !drawn(&view, "tool-out-a", cx));
    press_first(cx);
    assert!(drawn(&view, "tool-out-a", cx));
}

fn command(id: &str, output: &str) -> ToolCall {
    ToolCall {
        kind: "execute".to_owned(),
        raw_input: Some(serde_json::json!({"command": format!("ls {id}")})),
        ..call(id, output)
    }
}

#[gpui::test]
fn component_a_command_shows_what_it_ran_and_gave_back_until_folded(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show_calls(&view, vec![command("a", "listing")], None, cx);
    assert!(drawn(&view, "tool-in-a", cx) && drawn(&view, "tool-out-a", cx));
    press_first(cx);
    // The controls keep what was drawn before; forget it, then draw again.
    view.update(cx, |view, cx| {
        view.controls.borrow_mut().clear();
        cx.notify();
    });
    cx.run_until_parked();
    assert!(drawn(&view, "tool-a", cx));
    assert!(
        !drawn(&view, "tool-out-a", cx),
        "a click on its line folds it"
    );
}

#[gpui::test]
fn component_a_running_read_has_its_own_line_beside_finished_ones(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    let running = ToolCall {
        status: "in_progress".to_owned(),
        ..call("c", "")
    };
    show_calls(
        &view,
        vec![call("a", "1"), call("b", "2"), running],
        None,
        cx,
    );
    assert!(drawn(&view, "tool-reads-a", cx) && drawn(&view, "tool-c", cx));
}

fn change(lines: usize) -> ToolCall {
    ToolCall {
        kind: "edit".to_owned(),
        content: Vec::new(),
        raw_input: Some(serde_json::json!({"file_path": "src/a.rs"})),
        diffs: vec![orin_agents::ToolDiff {
            path: "src/a.rs".to_owned(),
            old_text: "old".to_owned(),
            new_text: vec!["new"; lines].join("\n"),
        }],
        ..call("e", "")
    }
}

#[gpui::test]
fn component_a_change_shows_its_diff_and_no_input(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show_calls(&view, vec![change(1)], None, cx);
    assert!(drawn(&view, "diff-e-0", cx) && drawn(&view, "diff-open-e-0", cx));
    assert!(!drawn(&view, "tool-in-e", cx), "the diff says what it took");
}

#[gpui::test]
fn component_a_long_diff_is_cut_until_it_is_opened(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show_calls(&view, vec![change(30)], None, cx);
    let cut = height(&view, "diff-e-0", cx).expect("drawn open");
    view.update(cx, |view, cx| view.toggle_open("diff-e-0", cx));
    cx.run_until_parked();
    let whole = height(&view, "diff-e-0", cx).expect("still drawn");
    assert!(whole > cut, "{whole} is taller than {cut}");
}

#[gpui::test]
fn component_a_call_waiting_for_permission_is_drawn_open(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    let calls = vec![call("a", "one"), call("b", "two")];
    show_calls(&view, calls, Some("b"), cx);
    assert!(drawn(&view, "tool-out-b", cx), "what is being asked about");
    assert!(!drawn(&view, "tool-out-a", cx));
}

#[gpui::test]
fn component_a_call_without_output_has_no_output_row(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show_calls(&view, vec![call("a", "")], Some("a"), cx);
    assert!(drawn(&view, "tool-a", cx));
    assert!(!drawn(&view, "tool-out-a", cx));
}

#[gpui::test]
fn component_a_long_output_is_cut_until_it_is_opened(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    let long = ["line"; 12].join("\n");
    show_calls(&view, vec![call("a", &long)], Some("a"), cx);
    let cut = height(&view, "tool-out-a", cx).expect("drawn open");
    view.update(cx, |view, cx| view.toggle_open("out-a", cx));
    cx.run_until_parked();
    let whole = height(&view, "tool-out-a", cx).expect("still drawn");
    assert!(whole > cut, "{whole} is taller than {cut}");
}

#[gpui::test]
fn regression_a_double_click_on_a_long_output_opens_it_once(cx: &mut TestAppContext) {
    // Each press opened or folded it, so a double click left it as it was.
    let (view, cx) = conversation(cx);
    let long = ["line"; 12].join("\n");
    show_calls(&view, vec![call("a", &long)], Some("a"), cx);
    let cut = height(&view, "tool-out-a", cx).expect("drawn open");
    let bounds = view.read_with(cx, |view, _| view.controls.borrow()["tool-out-a"].clone());
    let at = point(
        px(bounds.x + bounds.width / 2.),
        px(bounds.y + bounds.height / 2.),
    );
    for click_count in [1, 2] {
        cx.simulate_event(MouseDownEvent {
            button: MouseButton::Left,
            position: at,
            modifiers: Modifiers::none(),
            click_count,
            first_mouse: false,
        });
        cx.run_until_parked();
    }
    let whole = height(&view, "tool-out-a", cx).expect("still drawn");
    assert!(whole > cut, "{whole} is taller than {cut}");
}
