/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 17:22:37.060356
+ Revised: 	2026/12/27 04:04:01.172781
*/

//! A tile as a component: opening it from the keyboard, the turn time it shows, and the approval it
//! asks for.

use super::{AgentTile, OpenTile, Shown};
use crate::{agent_view::AgentView, test_session::session};
use gpui::{
    AppContext, Context, Entity, IntoElement, Modifiers, MouseButton, MouseDownEvent, Pixels,
    Point, Render, TestAppContext, VisualTestContext, Window, div, point, prelude::*, px,
};
use orin_agents::{
    AgentMessage, AgentStatus, MessageRole, PendingPermission, PermissionOption, ToolCall,
};
use orin_i18n::{Language, within};
use std::{
    cell::Cell,
    path::PathBuf,
    rc::Rc,
    sync::{Arc, Mutex},
    time::{Duration, SystemTime},
};

fn agent(cx: &mut TestAppContext) -> Entity<AgentView> {
    let session = Arc::new(Mutex::new(session()));
    cx.new(|cx| AgentView::new(session, PathBuf::new(), Default::default(), cx))
}

#[gpui::test]
fn regression_a_tile_opens_from_the_keyboard(cx: &mut TestAppContext) {
    let agent = agent(cx);
    let (tile, cx) = cx.add_window_view(|_, cx| AgentTile::new(agent, 0, Default::default(), cx));
    let opened = Rc::new(Cell::new(0));
    let count = opened.clone();
    cx.update(|_, cx| {
        cx.subscribe(&tile, move |_, _: &OpenTile, _| count.set(count.get() + 1))
            .detach();
    });
    cx.update(|window, _| window.focus_next());
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(opened.get(), 1);
}

#[gpui::test]
fn component_a_tile_follows_the_language_without_news_from_its_agent(cx: &mut TestAppContext) {
    let agent = agent(cx);
    let (tile, cx) = cx.add_window_view(|_, cx| AgentTile::new(agent, 0, Default::default(), cx));
    let title = |cx: &mut VisualTestContext| tile.read_with(cx, |tile, _| tile.shown.title.clone());
    assert_eq!(title(cx), "No task yet");
    within(Language::Galician, || {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        assert_eq!(title(cx), "Aínda sen tarefa");
    });
}

#[gpui::test]
fn regression_a_tile_made_mid_turn_shows_the_whole_turns_time(cx: &mut TestAppContext) {
    // It used to count from when the tile was first shown.
    let started = SystemTime::now() - Duration::from_secs(90);
    agent(cx).update(cx, |view, _| {
        let mut message = AgentMessage::new(MessageRole::User, "fix it");
        message.started = Some(started);
        view.snapshot.messages = vec![message].into_iter().map(Arc::new).collect();
        view.snapshot.status = AgentStatus::Working;
        assert_eq!(Shown::of(view).turn_started, Some(started));
        view.snapshot.status = AgentStatus::Ready;
        assert_eq!(Shown::of(view).turn_started, None, "no turn runs");
    });
}

fn request(id: &str) -> PendingPermission {
    PendingPermission {
        request_id: id.into(),
        title: "Terminal".into(),
        tool_call_id: "call".into(),
        options: vec![PermissionOption {
            option_id: "allow".into(),
            name: "Allow".into(),
            kind: "allow_once".into(),
        }],
    }
}

/// A tile in a window, whose agent waits on `request`.
fn asking<'a>(
    agent: &Entity<AgentView>,
    request: PendingPermission,
    cx: &'a mut TestAppContext,
) -> (Entity<AgentTile>, &'a mut VisualTestContext) {
    agent.update(cx, |view, _| {
        view.snapshot.pending_permissions = vec![request];
    });
    let shown = agent.clone();
    cx.add_window_view(|_, cx| AgentTile::new(shown, 0, Default::default(), cx))
}

/// The middle of the control `id` on `tile`.
fn middle(tile: &Entity<AgentTile>, id: &str, cx: &VisualTestContext) -> Point<Pixels> {
    tile.read_with(cx, |tile, _| {
        let drawn = tile.controls.borrow()[id].clone();
        point(
            px(drawn.x + drawn.width / 2.),
            px(drawn.y + drawn.height / 2.),
        )
    })
}

/// Whether the press of `click_count` at `position` asked the agent anything. Its session has
/// ended and refuses every answer, so the refusal tells.
fn asked(
    agent: &Entity<AgentView>,
    (position, click_count): (Point<Pixels>, usize),
    cx: &mut VisualTestContext,
) -> bool {
    agent.update(cx, |view, _| view.error = None);
    cx.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position,
        modifiers: Modifiers::none(),
        click_count,
        first_mouse: false,
    });
    agent.read_with(cx, |view, _| view.error.is_some())
}

#[gpui::test]
fn regression_a_double_click_never_answers_the_next_request(cx: &mut TestAppContext) {
    // The second press landed on the Allow of a request nobody had read.
    let agent = agent(cx);
    let (tile, cx) = asking(&agent, request("first"), cx);
    let allow = middle(&tile, "tile-0-permission-first-allow", cx);
    assert!(asked(&agent, (allow, 1), cx), "the first press answers");
    agent.update(cx, |view, _| {
        view.snapshot.pending_permissions = vec![request("second")];
    });
    tile.update(cx, |tile, cx| tile.refresh(cx));
    cx.run_until_parked();
    assert_eq!(middle(&tile, "tile-0-permission-second-allow", cx), allow);
    let opened = Rc::new(Cell::new(false));
    let seen = opened.clone();
    cx.update(|_, cx| {
        cx.subscribe(&tile, move |_, _: &OpenTile, _| seen.set(true))
            .detach();
    });
    assert!(
        !asked(&agent, (allow, 2), cx),
        "the second press answers nothing"
    );
    assert!(!opened.get(), "nor does it reach the tile behind");
}

#[gpui::test]
fn regression_a_tile_says_what_an_approval_would_run(cx: &mut TestAppContext) {
    // Its title alone, such as "Terminal", stood above the Allow button.
    agent(cx).update(cx, |view, _| {
        view.snapshot.pending_permissions = vec![request("first")];
        view.snapshot.tool_calls = vec![ToolCall {
            id: "call".into(),
            raw_input: Some(serde_json::json!({"command": "rm -rf build"})),
            ..ToolCall::default()
        }]
        .into_iter()
        .map(Arc::new)
        .collect();
        let asked = Shown::of(view).permission.expect("it asks");
        assert_eq!(asked.details, ["$ rm -rf build"]);
    });
}

#[gpui::test]
fn regression_a_double_click_on_the_last_request_does_not_open_the_agent(cx: &mut TestAppContext) {
    // The second press landed on the tile, whose button had gone.
    let agent = agent(cx);
    let (tile, cx) = asking(&agent, request("first"), cx);
    let allow = middle(&tile, "tile-0-permission-first-allow", cx);
    assert!(asked(&agent, (allow, 1), cx), "the first press answers");
    agent.update(cx, |view, _| view.snapshot.pending_permissions.clear());
    tile.update(cx, |tile, cx| tile.refresh(cx));
    cx.run_until_parked();
    let opened = Rc::new(Cell::new(0));
    let count = opened.clone();
    cx.update(|_, cx| {
        cx.subscribe(&tile, move |_, _: &OpenTile, _| count.set(count.get() + 1))
            .detach();
    });
    asked(&agent, (allow, 2), cx);
    assert_eq!(opened.get(), 0);
    asked(&agent, (allow, 1), cx);
    assert_eq!(opened.get(), 1, "a press of its own opens it");
}

/// A drawn tile whose agent asks to run `command`.
fn asking_to_run<'a>(
    command: &str,
    cx: &'a mut TestAppContext,
) -> (Entity<AgentTile>, &'a mut VisualTestContext) {
    let agent = agent(cx);
    agent.update(cx, |view, _| {
        view.snapshot.tool_calls = vec![ToolCall {
            id: "call".into(),
            raw_input: Some(serde_json::json!({"command": command})),
            ..ToolCall::default()
        }]
        .into_iter()
        .map(Arc::new)
        .collect();
    });
    asking(&agent, request("first"), cx)
}

#[gpui::test]
fn regression_a_tile_says_how_much_of_a_request_it_leaves_out(cx: &mut TestAppContext) {
    // Only the first line showed, so `cargo test` stood for all that would run.
    let (_tile, cx) = asking_to_run("cargo test\nrm -rf ~", cx);
    assert!(cx.debug_bounds("+1 more").is_some());
}

/// A tile as wide as the grid's narrowest column.
struct Column(Entity<AgentTile>);

const COLUMN: Pixels = px(320.);

impl Render for Column {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(COLUMN).child(self.0.clone())
    }
}

#[gpui::test]
fn component_every_line_left_out_is_counted_and_the_count_is_never_cut(cx: &mut TestAppContext) {
    let long = "x".repeat(400);
    let (tile, cx) = asking_to_run(
        &vec![long; 30].join(
            "
",
        ),
        cx,
    );
    let (_column, cx) = cx.add_window_view(|_, _| Column(tile));
    let note = cx.debug_bounds("+29 more").expect("the count is drawn");
    assert!(
        note.size.width > px(0.) && note.right() < COLUMN,
        "{note:?}"
    );
}

#[gpui::test]
fn component_a_request_of_one_line_leaves_nothing_out(cx: &mut TestAppContext) {
    let (_tile, cx) = asking_to_run("cargo test", cx);
    for note in ["+0 more", "+1 more"] {
        assert!(cx.debug_bounds(note).is_none(), "{note}");
    }
}
