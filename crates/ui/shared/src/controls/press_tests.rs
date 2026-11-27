// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 17:03:20.065695
//+ Revised: 	2026/11/25 19:51:05.895334
// -----------------------------------------------------------------------------

//! Which presses of a double click act on a control, and what is recorded of one that is cut.

use super::{ControlSpec, Controls};
use gpui::{
    Context, Entity, IntoElement, Modifiers, MouseButton, MouseDownEvent, Render, TestAppContext,
    VisualTestContext, Window, div, point, prelude::*, px,
};

/// A control that acts on each press beside one that acts on the first, in a row cut after 60
/// pixels.
struct Cut {
    controls: Controls,
    pressed: Vec<&'static str>,
}

impl Render for Cut {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let note = |id: &'static str| {
            move |view: &mut Self, _: &mut Window, _: &mut Context<Self>| view.pressed.push(id)
        };
        let each = ControlSpec::new("each", &self.controls, cx).text("a", note("each"));
        let first = ControlSpec::new("first", &self.controls, cx)
            .single_press()
            .text("a label that is far too long", note("first"));
        div()
            .flex()
            .w(px(60.))
            .overflow_hidden()
            .children([each, first])
    }
}

fn cut_row(cx: &mut TestAppContext) -> (Entity<Cut>, &mut VisualTestContext) {
    cx.add_window_view(|_, _| Cut {
        controls: Controls::default(),
        pressed: Vec::new(),
    })
}

/// Presses the control `id`, as the `click_count`th press of a quick series.
fn press(view: &Entity<Cut>, id: &str, click_count: usize, cx: &mut VisualTestContext) {
    let bounds = view.read_with(cx, |view, _| view.controls.borrow()[id].clone());
    cx.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position: point(px(bounds.x + 4.), px(bounds.y + 4.)),
        modifiers: Modifiers::none(),
        click_count,
        first_mouse: false,
    });
}

#[gpui::test]
fn component_only_the_first_press_of_a_double_click_acts_where_one_is_asked_for(
    cx: &mut TestAppContext,
) {
    let (view, cx) = cut_row(cx);
    for id in ["each", "first"] {
        press(&view, id, 1, cx);
        press(&view, id, 2, cx);
    }
    view.read_with(cx, |view, _| {
        assert_eq!(view.pressed, ["each", "each", "first"]);
    });
}

#[gpui::test]
fn regression_a_control_cut_at_its_side_is_recorded_so(cx: &mut TestAppContext) {
    // Only what is left of it was recorded, so a test never saw that a control was cut.
    let (view, cx) = cut_row(cx);
    view.read_with(cx, |view, _| {
        let controls = view.controls.borrow();
        assert!(!controls["each"].clipped_x);
        assert!(controls["first"].clipped_x);
    });
}
