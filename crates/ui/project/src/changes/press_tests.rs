// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/26 11:12:57.090366
//+ Revised: 	2026/11/26 15:30:45.136899
// -----------------------------------------------------------------------------

//! The changed files' buttons pressed with the mouse.

use super::{ChangesEvent, keyboard_tests::listed};
use gpui::{Modifiers, MouseButton, MouseDownEvent, point, px};
use std::{cell::RefCell, rc::Rc};

#[gpui::test]
fn regression_a_double_click_on_open_file_opens_it_once(cx: &mut gpui::TestAppContext) {
    // Both presses asked for the file, so it was read twice.
    let (view, cx) = listed(cx);
    let opened = Rc::new(RefCell::new(0));
    let heard = opened.clone();
    cx.update(|_, cx| {
        cx.subscribe(&view, move |_, _: &ChangesEvent, _| {
            *heard.borrow_mut() += 1
        })
        .detach();
    });
    let button = view.read_with(cx, |view, _| view.controls.borrow()["changes-open"].clone());
    let at = point(
        px(button.x + button.width / 2.),
        px(button.y + button.height / 2.),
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
    assert_eq!(*opened.borrow(), 1);
}
