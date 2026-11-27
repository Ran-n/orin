// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 20:48:55.253849
//+ Revised: 	2026/11/18 00:34:05.565609
// -----------------------------------------------------------------------------

//! The title bar is the window's caption: a press on its empty space must reach Windows
//! unclaimed, or gpui reports it handled and Windows never moves the window.

use super::{draw, open, workbench};
use crate::theme;
use gpui::{Modifiers, MouseButton, Pixels, Point, VisualTestContext, point, px};

/// Move the pointer to `at` and press there, as Windows reports a press on the caption; whether
/// a focus handle claimed the press (`prevent_default`), which gpui reports to Windows as handled.
fn claimed(at: Point<Pixels>, cx: &mut VisualTestContext) -> bool {
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.update(|window, _| window.default_prevented())
}

#[gpui::test]
fn regression_a_press_on_the_title_bar_drag_space_is_left_to_the_system(
    cx: &mut gpui::TestAppContext,
) {
    let (view, cx, _folder) = open(workbench(), cx);
    draw(&view, 1280., cx);
    let center = view.read_with(cx, |workspace, _| {
        workspace.controls.borrow()["command-center"].clone()
    });
    let middle = theme::metric(theme::TITLE_BAR_HEIGHT) / 2.;
    let drag = point(px(center.x + center.width + 16.), px(middle));
    assert!(
        !claimed(drag, cx),
        "the drag space must not claim the press"
    );
    // The probe sees a claim: a press below the title bar still focuses the workspace.
    assert!(
        claimed(point(px(640.), px(400.)), cx),
        "the body keeps its focus handling"
    );
}
