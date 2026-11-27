// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 06:40:50.278427
//+ Revised: 	2026/11/26 15:30:44.744875
// -----------------------------------------------------------------------------

//! Tool calls in a drawn conversation: which fold into one line, which are drawn open, and how the
//! keyboard opens a run, a call and a long output.

use super::{
    AgentView,
    component_tests::{conversation, show, snapshot},
};
use gpui::{
    Entity, Modifiers, MouseButton, MouseDownEvent, TestAppContext, VisualTestContext, point, px,
};
use orin_agents::{AgentMessage, AgentStatus, MessageRole, PendingPermission, ToolCall};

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
    calling.messages = vec![AgentMessage::new(MessageRole::User, "look")];
    calling.tool_calls = calls;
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
fn component_a_run_of_calls_is_one_line_until_it_is_opened(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    show_calls(&view, vec![call("a", "one"), call("b", "two")], None, cx);
    assert!(drawn(&view, "tool-run-1", cx));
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
    assert!(!drawn(&view, "tool-run-1", cx) && !drawn(&view, "tool-out-a", cx));
    press_first(cx);
    assert!(drawn(&view, "tool-out-a", cx));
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
