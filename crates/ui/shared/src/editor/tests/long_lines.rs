// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 16:27:18.250647
//+ Revised: 	2026/11/25 19:51:07.668449
// -----------------------------------------------------------------------------

//! A very long line is drawn only as far as code is coloured, and its cut is marked.

use super::*;
use orin_syntax::MAX_LINE;

#[gpui::test]
fn regression_a_huge_line_is_shaped_only_to_the_limit(cx: &mut TestAppContext) {
    // A minified file is one line: all of it was shaped again for every key.
    let (_directory, _project, editor, cx) = file_editor(cx, &"é".repeat(MAX_LINE));
    let width = update(&editor, cx, |view, _, _| {
        let line = &view.lines[0];
        let drawn = &line.shaped.as_ref().unwrap().text;
        assert!(drawn.len() <= MAX_LINE + "…".len(), "{}", drawn.len());
        assert!(drawn.ends_with('…'), "the cut is marked");
        assert_eq!(line.len, 2 * MAX_LINE, "the line is all there");
        view.content_width()
    });
    assert!(width < 200_000., "nothing to scroll to past the mark");
}

#[gpui::test]
fn component_the_caret_past_the_limit_is_drawn_at_the_mark(cx: &mut TestAppContext) {
    let (_directory, _project, editor, cx) = file_editor(cx, &"x".repeat(MAX_LINE * 2));
    cx.simulate_keystrokes("end");
    cx.run_until_parked();
    update(&editor, cx, |view, _, _| {
        let caret = view.caret();
        assert_eq!(caret, MAX_LINE * 2);
        let bounds = view.bounds.unwrap();
        let at = view.caret_bounds(caret, bounds).unwrap();
        assert_eq!(at, view.caret_bounds(MAX_LINE, bounds).unwrap());
    });
}

#[gpui::test]
fn component_a_click_past_the_mark_lands_on_a_character(cx: &mut TestAppContext) {
    let (_directory, _project, editor, cx) = file_editor(cx, &"é".repeat(MAX_LINE));
    update(&editor, cx, |view, _, _| {
        let offset = view.offset_at_row(0, px(9_999_999.)).unwrap();
        assert!(offset <= MAX_LINE, "{offset}");
        assert!(view.buffer().text().is_char_boundary(offset));
    });
}

#[gpui::test]
fn component_a_line_at_the_limit_is_drawn_whole(cx: &mut TestAppContext) {
    let (_directory, _project, editor, cx) = file_editor(cx, &"x".repeat(MAX_LINE));
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.lines[0].shaped.as_ref().unwrap().text.len(), MAX_LINE);
    });
}
