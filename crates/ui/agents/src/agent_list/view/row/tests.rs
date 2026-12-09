/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 04:01:12.787437
+ Revised: 	2026/12/02 16:35:28.804483
*/

//! A row's title and model at the agents column's width in a 1000 px window: short ones are shown
//! whole; when both are long the model gives way first, to a few letters, the title takes the rest,
//! and neither runs into the other or into ×.

use super::LABEL_MIN;
use crate::agent_list::{
    AgentList,
    session_tests::{Background, empty_list, shared, start},
};
use gpui::{
    AppContext, Bounds, Context, Entity, IntoElement, Pixels, Render, TestAppContext,
    VisualTestContext, Window, div, prelude::*, px,
};
use orin_agents::{AgentMessage, AgentStatus, ConfigChoice, ConfigOption, MessageRole};
use std::sync::Arc;

/// The agents column's width in a 1000 px window, which the row fills.
const COLUMN: f32 = 236.0;
const LONG_TITLE: &str =
    "Make the welcome screen greet returning users by name and remember the last project";
const LONG_MODEL: &str = "Claude Opus 4.5 with extended thinking and a very long name";

/// The agents column: the list at a fixed width, as the window's layout places it.
struct Column {
    list: Entity<AgentList>,
    width: f32,
}

impl Render for Column {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(self.width)).h_full().child(self.list.clone())
    }
}

/// One session whose first message is `title`, running the model named `model`, in a column
/// `COLUMN` wide.
fn row<'a>(
    title: &str,
    model: &str,
    cx: &'a mut TestAppContext,
) -> (Entity<Column>, &'a mut VisualTestContext) {
    let shared = shared(Background::Working, cx);
    let (column, cx) = cx.add_window_view(|_, cx| Column {
        list: cx.new(|_| empty_list(&shared)),
        width: COLUMN,
    });
    let list = column.read_with(cx, |column, _| column.list.clone());
    list.update(cx, |list, cx| {
        start(list, 1, cx);
        let view = list.agents[0].view.clone();
        view.update(cx, |view, _| {
            view.snapshot.status = AgentStatus::Ready;
            let said = AgentMessage::new(MessageRole::User, title);
            view.snapshot.messages = vec![Arc::new(said)];
            view.snapshot.config_options = vec![named_model(model)];
        });
        cx.notify();
    });
    cx.run_until_parked();
    (column, cx)
}

fn named_model(name: &str) -> ConfigOption {
    ConfigOption {
        id: "model".into(),
        name: "Model".into(),
        category: Some("model".into()),
        current: "chosen".into(),
        choices: vec![ConfigChoice {
            value: "chosen".into(),
            name: name.into(),
            description: None,
        }],
        legacy_model: false,
    }
}

/// The drawn title and model of the first row, and where its × starts.
fn drawn(
    column: &Entity<Column>,
    cx: &mut VisualTestContext,
) -> (Bounds<Pixels>, Bounds<Pixels>, Pixels) {
    let title = cx
        .debug_bounds("agent-session-title-0")
        .expect("the title is drawn");
    let model = cx
        .debug_bounds("agent-session-model-0")
        .expect("the model is drawn");
    let close = column.read_with(cx, |column, cx| {
        column.list.read(cx).controls.borrow()["close-agent-0"].x
    });
    (title, model, px(close))
}

#[gpui::test]
fn component_long_title_and_model_each_give_way_and_never_overlap(cx: &mut TestAppContext) {
    let (column, cx) = row(LONG_TITLE, LONG_MODEL, cx);
    let (title, model, close) = drawn(&column, cx);
    assert!(
        title.right() <= model.left(),
        "{title:?} runs into {model:?}"
    );
    assert!(model.right() <= close, "{model:?} runs into × at {close:?}");
    let narrowest = px(LABEL_MIN) - px(0.5);
    assert!(
        model.size.width >= narrowest,
        "the model keeps a few letters: {model:?}"
    );
    assert!(
        title.size.width > model.size.width * 2.,
        "the title wins the space: {title:?} beside {model:?}"
    );
}

#[gpui::test]
fn component_short_title_and_model_are_shown_whole(cx: &mut TestAppContext) {
    let (column, cx) = row("Fix it", "Fixture Fast", cx);
    let (title, model, close) = drawn(&column, cx);
    assert!(title.right() <= model.left() && model.right() <= close);
    assert!(
        model.size.width > px(LABEL_MIN),
        "a model with room isn't shrunk: {model:?}"
    );
    column.update(cx, |column, cx| {
        column.width = COLUMN * 3.;
        cx.notify();
    });
    cx.run_until_parked();
    let (roomy_title, roomy, _) = drawn(&column, cx);
    assert_eq!(
        model.size.width, roomy.size.width,
        "nothing of a short model is cut"
    );
    assert!(title.size.width > px(0.) && roomy_title.size.width >= title.size.width);
}
