/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 23:45:17.735754
+ Revised: 	2026/12/02 16:35:30.361192
*/

//! The checkbox: a click or Space toggles it, a disabled one ignores both, and the driver finds
//! it under its id with its availability.

use super::{ControlSpec, Controls, Tick, tab_moves_focus};
use gpui::{
    Context, Entity, FocusHandle, IntoElement, Modifiers, Render, TestAppContext,
    VisualTestContext, Window, div, point, prelude::*, px,
};

/// Two checkboxes, the second disabled, in an area that takes the keyboard.
struct Form {
    controls: Controls,
    focus: FocusHandle,
    on: bool,
    locked: bool,
}

impl Render for Form {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let on = ControlSpec::new("on", &self.controls, cx).checkbox(
            self.on,
            "Sync",
            |view: &mut Self, _, cx| {
                view.on = !view.on;
                cx.notify();
            },
        );
        let locked = ControlSpec::new("locked", &self.controls, cx)
            .enabled(false)
            .checkbox(self.locked, "Locked", |view: &mut Self, _, cx| {
                view.locked = !view.locked;
                cx.notify();
            });
        tab_moves_focus(div().size_full().flex().flex_col().track_focus(&self.focus))
            .child(on)
            .child(locked)
    }
}

fn form(cx: &mut TestAppContext) -> (Entity<Form>, &mut VisualTestContext) {
    let (view, cx) = cx.add_window_view(|_, cx| Form {
        controls: Controls::default(),
        focus: cx.focus_handle(),
        on: true,
        locked: false,
    });
    cx.update(|window, cx| window.focus(&view.read(cx).focus));
    cx.run_until_parked();
    (view, cx)
}

/// Clicks the middle of the control `id`, its label rather than its box.
fn click(view: &Entity<Form>, id: &str, cx: &mut VisualTestContext) {
    let bounds = view.read_with(cx, |view, _| view.controls.borrow()[id].clone());
    let middle = point(
        px(bounds.x + bounds.width / 2.),
        px(bounds.y + bounds.height / 2.),
    );
    cx.simulate_click(middle, Modifiers::none());
    cx.run_until_parked();
}

#[test]
fn unit_a_setting_that_is_on_reads_as_a_ticked_box() {
    assert_eq!(Tick::from(true), Tick::On);
    assert_eq!(Tick::from(false), Tick::Off);
}

#[gpui::test]
fn component_a_click_anywhere_on_the_row_toggles_it(cx: &mut TestAppContext) {
    let (view, cx) = form(cx);
    click(&view, "on", cx);
    assert!(
        !view.read_with(cx, |view, _| view.on),
        "the click ticked it off"
    );
    click(&view, "on", cx);
    assert!(view.read_with(cx, |view, _| view.on), "and on again");
}

#[gpui::test]
fn component_space_toggles_the_checkbox_that_has_the_keyboard(cx: &mut TestAppContext) {
    let (view, cx) = form(cx);
    cx.simulate_keystrokes("tab space");
    assert!(
        !view.read_with(cx, |view, _| view.on),
        "Space ticked it off"
    );
    cx.simulate_keystrokes("enter");
    assert!(view.read_with(cx, |view, _| view.on), "Enter ticked it on");
}

#[gpui::test]
fn component_a_disabled_checkbox_ignores_the_mouse_and_the_keyboard(cx: &mut TestAppContext) {
    let (view, cx) = form(cx);
    click(&view, "locked", cx);
    // Tab passes the disabled one over, so the keys never reach it.
    cx.simulate_keystrokes("tab tab space");
    view.read_with(cx, |view, _| {
        assert!(!view.locked, "a disabled checkbox stays as it was");
    });
}

#[gpui::test]
fn component_the_driver_finds_each_checkbox_with_its_availability(cx: &mut TestAppContext) {
    let (view, cx) = form(cx);
    view.read_with(cx, |view, _| {
        let controls = view.controls.borrow();
        assert!(controls["on"].enabled);
        assert!(!controls["locked"].enabled);
        assert!(
            controls["on"].width > controls["on"].height,
            "the label is part of the control"
        );
    });
}
