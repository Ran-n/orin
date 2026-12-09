/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:26:04.987806
+ Revised: 	2026/12/02 16:35:26.936195
*/

//! The meter in the message box: drawn past the threshold the setting reads, hidden below it and
//! for agents that report no usage.

use crate::{
    agent_layout::context_meter::CONTEXT_METER,
    agent_view::{
        AgentView,
        component_tests::{conversation, show, snapshot},
    },
};
use gpui::{Entity, ParentElement, Styled, TestAppContext, VisualTestContext};
use orin_agents::{AgentStatus, ContextUsage};
use orin_settings::ContextFrom;
use std::{cell::Cell, rc::Rc};

fn meter_drawn(view: &Entity<AgentView>, cx: &mut VisualTestContext) -> bool {
    // The registry keeps what earlier frames drew; only this frame's controls count.
    view.read_with(cx, |view, _| view.controls.borrow_mut().clear());
    cx.draw(
        gpui::Point::default(),
        gpui::size(gpui::px(800.), gpui::px(600.)),
        |_, _| gpui::div().size_full().child(view.clone()),
    );
    view.read_with(cx, |view, _| {
        view.controls.borrow().contains_key(CONTEXT_METER)
    })
}

fn used(view: &Entity<AgentView>, percent: Option<u64>, cx: &mut VisualTestContext) {
    let mut ready = snapshot(AgentStatus::Ready);
    ready.usage = percent.map(|percent| ContextUsage {
        used: percent * 2_000,
        size: 200_000,
        cost: None,
    });
    show(view, ready, cx);
}

#[gpui::test]
fn component_the_meter_shows_past_the_chosen_threshold(cx: &mut TestAppContext) {
    let (view, cx) = conversation(cx);
    let from = Rc::new(Cell::new(ContextFrom::Half));
    let setting = from.clone();
    view.update(cx, |view, _| {
        view.meter_from = Rc::new(move |_| setting.get())
    });
    used(&view, None, cx);
    assert!(!meter_drawn(&view, cx), "an agent without usage has none");
    used(&view, Some(50), cx);
    assert!(!meter_drawn(&view, cx), "half isn't past half");
    used(&view, Some(62), cx);
    assert!(meter_drawn(&view, cx));
    from.set(ContextFrom::ThreeQuarters);
    assert!(!meter_drawn(&view, cx), "the setting is read when drawn");
    from.set(ContextFrom::Zero);
    used(&view, Some(0), cx);
    assert!(meter_drawn(&view, cx), "0% shows it from the first report");
}
