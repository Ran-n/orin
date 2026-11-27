// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 19:40:31.581200
//+ Revised: 	2026/11/23 19:40:31.581200
// -----------------------------------------------------------------------------

//! Tab brings the control it reaches into view, through every scrolling area around it.

use super::{ControlSpec, Controls, Press, pressable, reveals_focus, tab_moves_focus};
use crate::editor::TextEditor;
use gpui::{
    Context, Entity, FocusHandle, IntoElement, Modifiers, Pixels, Render, ScrollHandle,
    TestAppContext, VisualTestContext, Window, div, point, prelude::*, px,
};
use std::rc::Rc;

const ROWS: usize = 12;

/// A list of rows in the middle of a page, both scrolling and both shorter than their content.
struct Page {
    controls: Controls,
    focus: FocusHandle,
    page: ScrollHandle,
    list: ScrollHandle,
    field: Entity<TextEditor>,
}

impl Page {
    fn row(&self, row: usize, cx: &Context<Self>) -> impl IntoElement + use<> {
        let press: Press<Self> = Rc::new(|_, _, cx| cx.notify());
        let id = format!("row-{row}");
        let content = div()
            .id(gpui::SharedString::from(id.clone()))
            .h(px(40.))
            .flex_shrink_0()
            .child(super::measured(id, true, &self.controls));
        pressable(content, 0, cx, press)
    }
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let button = |id: &'static str| {
            ControlSpec::new(id, &self.controls, cx).text(id, |_: &mut Self, _, cx| cx.notify())
        };
        let list = div()
            .id("list")
            .h(px(120.))
            .flex_shrink_0()
            .overflow_y_scroll();
        let page = div().id("page").h(px(200.)).w(px(300.)).overflow_y_scroll();
        let gap = || div().h(px(250.)).flex_shrink_0();
        tab_moves_focus(div().size_full().track_focus(&self.focus)).child(
            reveals_focus(page, &self.page)
                .child(button("top"))
                .child(gap())
                .child(
                    reveals_focus(list, &self.list)
                        .children((0..ROWS).map(|row| self.row(row, cx))),
                )
                .child(gap())
                .child(div().h(px(40.)).flex_shrink_0().child(self.field.clone()))
                .child(gap()),
        )
    }
}

fn page(cx: &mut TestAppContext) -> (Entity<Page>, &mut VisualTestContext) {
    let (view, cx) = cx.add_window_view(|_, cx| {
        let controls = Controls::default();
        Page {
            focus: cx.focus_handle(),
            page: ScrollHandle::new(),
            list: ScrollHandle::new(),
            field: cx.new(|cx| TextEditor::prompt("field", controls.clone(), cx)),
            controls,
        }
    });
    cx.update(|window, cx| window.focus(&view.read(cx).focus));
    cx.run_until_parked();
    (view, cx)
}

fn press(keys: &str, times: usize, cx: &mut VisualTestContext) {
    for _ in 0..times {
        cx.simulate_keystrokes(keys);
    }
    cx.run_until_parked();
}

/// How far the page and the list are scrolled down.
fn scrolled(view: &Entity<Page>, cx: &mut VisualTestContext) -> (Pixels, Pixels) {
    view.read_with(cx, |view, _| (-view.page.offset().y, -view.list.offset().y))
}

/// Whether all of `id` is inside the page and the list.
fn in_view(view: &Entity<Page>, id: &str, cx: &mut VisualTestContext) -> bool {
    let drawn = cx.update(|window, cx| {
        window.refresh();
        view.read(cx).controls.borrow_mut().clear();
        view.clone()
    });
    cx.run_until_parked();
    drawn.read_with(cx, |view, _| {
        let controls = view.controls.borrow();
        // Only the visible part is measured, less the ring while it has the keyboard.
        controls
            .get(id)
            .is_some_and(|control| control.height >= 40. - 2. * super::RING)
    })
}

#[gpui::test]
fn regression_tab_scrolls_each_area_to_the_control_it_reaches(cx: &mut TestAppContext) {
    // The keyboard went on past the edge of the page, out of sight.
    let (view, cx) = page(cx);
    press("tab", 2, cx);
    assert!(in_view(&view, "row-0", cx), "the page scrolls to the list");
    press("tab", ROWS - 1, cx);
    let last = format!("row-{}", ROWS - 1);
    assert!(in_view(&view, &last, cx), "and the list to its last row");
    assert!(!in_view(&view, "row-0", cx));
}

#[gpui::test]
fn regression_shift_tab_scrolls_back_up(cx: &mut TestAppContext) {
    let (view, cx) = page(cx);
    press("tab", ROWS + 1, cx);
    press("shift-tab", ROWS - 1, cx);
    assert!(in_view(&view, "row-0", cx));
    press("shift-tab", 1, cx);
    let (page, _) = scrolled(&view, cx);
    assert_eq!(page, px(0.), "the first control is at the very top");
}

#[gpui::test]
fn regression_tab_scrolls_to_a_text_field(cx: &mut TestAppContext) {
    let (view, cx) = page(cx);
    press("tab", ROWS + 2, cx);
    cx.update(|window, cx| {
        let view = view.read(cx);
        assert!(view.field.read(cx).focus.is_focused(window));
    });
    assert!(in_view(&view, "field", cx));
}

#[gpui::test]
fn component_a_control_in_view_and_a_press_of_the_mouse_move_nothing(cx: &mut TestAppContext) {
    let (view, cx) = page(cx);
    press("tab", 3, cx);
    let before = scrolled(&view, cx);
    press("shift-tab", 1, cx);
    assert_eq!(scrolled(&view, cx), before, "row-0 is in view already");

    // Half a row shows at the edge: a press leaves it so.
    view.update(cx, |view, cx| {
        view.list.set_offset(point(px(0.), px(-100.)));
        cx.notify();
    });
    cx.run_until_parked();
    let before = scrolled(&view, cx);
    let row = view.read_with(cx, |view, _| view.controls.borrow()["row-2"].clone());
    let at = point(px(row.x + 4.), px(row.y + 2.));
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(scrolled(&view, cx), before);
}

#[gpui::test]
fn component_a_field_clicked_at_the_edge_takes_the_keyboard_and_moves_nothing(
    cx: &mut TestAppContext,
) {
    let (view, cx) = page(cx);
    press("tab", ROWS + 2, cx);
    // Scroll so the field only just shows at the bottom, with the keyboard elsewhere.
    view.update(cx, |view, cx| {
        let offset = view.page.offset();
        let field = view.controls.borrow()["field"].clone();
        let edge = view.page.bounds().bottom() - px(10.);
        view.page
            .set_offset(point(offset.x, offset.y + edge - px(field.y)));
        cx.notify();
    });
    cx.update(|window, cx| window.focus(&view.read(cx).focus));
    cx.run_until_parked();
    let before = scrolled(&view, cx);
    let at = view.read_with(cx, |view, _| {
        point(px(20.), view.page.bounds().bottom() - px(5.))
    });
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
    cx.update(|window, cx| {
        let view = view.read(cx);
        assert!(view.field.read(cx).focus.is_focused(window));
    });
    assert_eq!(scrolled(&view, cx), before);
}
