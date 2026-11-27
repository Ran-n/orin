// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:57:10.885205
//+ Revised: 	2026/11/23 16:57:10.885205
// -----------------------------------------------------------------------------

//! A file's canvas fits its text: counted once per change, and as wide as its lines are drawn.

use super::*;

#[gpui::test]
fn regression_a_line_wider_than_its_estimate_can_be_scrolled_to_its_end(cx: &mut TestAppContext) {
    // Tabs and wide characters take more than the estimate, and the line's end was cut off.
    let (_directory, _project, editor, cx) = file_editor(cx, &"漢".repeat(200));
    cx.run_until_parked();
    update(&editor, cx, |view, _, _| {
        let shaped = view.lines[0].shaped.as_ref().unwrap().width;
        let left = view.geometry().left;
        assert!(view.content_width() > left + f32::from(shaped));
    });
}

#[gpui::test]
fn component_the_canvas_follows_the_text(cx: &mut TestAppContext) {
    let (_directory, _project, editor, cx) = file_editor(cx, "a\nb");
    update(&editor, cx, |view, _, _| assert_eq!(view.line_count(), 2));
    let before = update(&editor, cx, |view, _, cx| {
        let width = view.content_width();
        view.replace(0..0, &"wide ".repeat(400), cx);
        view.replace(0..0, "\n\n", cx);
        width
    });
    cx.run_until_parked();
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.line_count(), 4);
        assert!(view.content_width() > before);
    });
}
