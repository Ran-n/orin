// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:02:11.701864
//+ Revised: 	2026/11/25 19:51:06.004850
// -----------------------------------------------------------------------------

//! Controls from the keyboard: the tab order, pressing with Enter and Space, and the mouse
//! leaving the keyboard where it was.

use super::{ControlSpec, Controls, Emphasis, tab_moves_focus};
use gpui::{
    Context, Entity, FocusHandle, IntoElement, Modifiers, Render, TestAppContext,
    VisualTestContext, Window, div, point, prelude::*, px,
};

/// A row of three buttons, the middle one disabled, in an area that takes the keyboard.
struct Toolbar {
    controls: Controls,
    focus: FocusHandle,
    pressed: Vec<&'static str>,
}

impl Render for Toolbar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let button = |id: &'static str, enabled: bool| {
            ControlSpec::new(id, &self.controls, cx)
                .enabled(enabled)
                .emphasis(Emphasis::Primary)
                .text(id, move |view: &mut Self, _, cx| {
                    view.pressed.push(id);
                    cx.notify();
                })
        };
        let row = [
            button("first", true),
            button("off", false),
            button("last", true),
        ];
        tab_moves_focus(div().size_full().track_focus(&self.focus)).children(row)
    }
}

fn toolbar(cx: &mut TestAppContext) -> (Entity<Toolbar>, &mut VisualTestContext) {
    let (view, cx) = cx.add_window_view(|_, cx| Toolbar {
        controls: Controls::default(),
        focus: cx.focus_handle(),
        pressed: Vec::new(),
    });
    cx.update(|window, cx| window.focus(&view.read(cx).focus));
    cx.run_until_parked();
    (view, cx)
}

fn pressed(view: &Entity<Toolbar>, cx: &mut VisualTestContext) -> Vec<&'static str> {
    view.update(cx, |view, _| std::mem::take(&mut view.pressed))
}

#[gpui::test]
fn regression_tab_reaches_each_enabled_control_and_enter_or_space_presses_it(
    cx: &mut TestAppContext,
) {
    // No control could be reached or pressed without the mouse.
    let (view, cx) = toolbar(cx);
    cx.simulate_keystrokes("enter");
    assert!(
        pressed(&view, cx).is_empty(),
        "nothing has the keyboard yet"
    );
    cx.simulate_keystrokes("tab enter tab space");
    assert_eq!(
        pressed(&view, cx),
        ["first", "last"],
        "a disabled one is passed over"
    );
    cx.simulate_keystrokes("shift-tab space ctrl-enter shift-space");
    assert_eq!(pressed(&view, cx), ["first"], "only the plain keys press");
}

#[gpui::test]
fn component_the_mouse_presses_without_taking_the_keyboard(cx: &mut TestAppContext) {
    let (view, cx) = toolbar(cx);
    let bounds = view.read_with(cx, |view, _| view.controls.borrow()["first"].clone());
    let at = point(px(bounds.x + 4.), px(bounds.y + 4.));
    cx.simulate_click(at, Modifiers::none());
    assert_eq!(pressed(&view, cx), ["first"]);
    cx.update(|window, cx| assert!(view.read(cx).focus.is_focused(window)));
}

#[gpui::test]
fn component_the_ring_does_not_resize_a_control(cx: &mut TestAppContext) {
    let (view, cx) = toolbar(cx);
    let size = |cx: &mut VisualTestContext| {
        view.read_with(cx, |view, _| {
            let bounds = view.controls.borrow()["first"].clone();
            (bounds.width, bounds.height)
        })
    };
    let before = size(cx);
    cx.simulate_keystrokes("tab");
    cx.run_until_parked();
    let content = size(cx);
    // The measured overlay lies inside the ring, so it loses the ring and nothing more.
    let lost = (before.0 - content.0, before.1 - content.1);
    assert_eq!(lost, (2. * super::RING, 2. * super::RING));
}

/// One control transparent at rest in a group of its own, on an area that takes the keyboard.
struct Revealed {
    controls: Controls,
    focus: FocusHandle,
    pressed: Vec<&'static str>,
}

impl Render for Revealed {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let close = ControlSpec::new("close", &self.controls, cx)
            .revealed_in("row")
            .text("x", move |view: &mut Self, _, cx| {
                view.pressed.push("close");
                cx.notify();
            });
        let row = div().group("row").child(close);
        tab_moves_focus(div().size_full().track_focus(&self.focus)).child(row)
    }
}

#[gpui::test]
fn regression_a_revealed_control_is_still_reached_and_pressed_by_the_keyboard(
    cx: &mut TestAppContext,
) {
    // Transparent at rest, the control must still take the keyboard: its focus is what shows it.
    let (view, cx) = cx.add_window_view(|_, cx| Revealed {
        controls: Controls::default(),
        focus: cx.focus_handle(),
        pressed: Vec::new(),
    });
    cx.update(|window, cx| window.focus(&view.read(cx).focus));
    cx.run_until_parked();
    cx.simulate_keystrokes("tab enter");
    let pressed = view.update(cx, |view, _| std::mem::take(&mut view.pressed));
    assert_eq!(pressed, ["close"]);
}
