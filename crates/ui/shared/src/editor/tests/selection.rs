// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:41.882921
//+ Revised: 	2026/11/18 00:33:57.757219
// -----------------------------------------------------------------------------

//! Moving and selecting by what the user sees: graphemes, lines, the mouse.

use super::*;

#[gpui::test]
fn shift_navigation_extends_and_contracts_selection_by_grapheme(cx: &mut TestAppContext) {
    let (editor, cx) = prompt(cx);
    cx.simulate_input("a🌱e\u{301}");
    cx.simulate_keystrokes("shift-left");
    update(&editor, cx, |view, window, cx| {
        assert_eq!(view.buffer().selection(), 5..8);
        assert!(
            view.selected_text_range(false, window, cx)
                .unwrap()
                .reversed
        );
    });
    cx.simulate_keystrokes("shift-left shift-right");
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.buffer().selection(), 5..8)
    });
    cx.simulate_keystrokes("right");
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.buffer().selection(), 8..8)
    });
}

#[gpui::test]
fn grapheme_deletion_and_line_navigation_keep_valid_cursor_offsets(cx: &mut TestAppContext) {
    let (editor, cx) = prompt(cx);
    cx.simulate_input("a🌱e\u{301}\nsecond");
    cx.simulate_keystrokes("home up end backspace");
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.buffer().text(), "a🌱\nsecond");
        assert_eq!(view.buffer().selection(), 5..5);
    });
    cx.simulate_keystrokes("backspace");
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.buffer().text(), "a\nsecond")
    });
}

#[gpui::test]
fn mouse_drag_uses_shaped_text_geometry_for_unicode_selection(cx: &mut TestAppContext) {
    let (editor, cx) = prompt(cx);
    cx.simulate_input("a🌱é");
    let (start, end) = update(&editor, cx, |view, _, _| {
        let bounds = view.bounds.unwrap();
        // A prompt's lines are wrapped; this short one is a single drawn row.
        let line = &view.lines[0].wrapped.as_ref().unwrap().unwrapped_layout;
        let y = bounds.top() + px(20.);
        (
            point(bounds.left() + px(12.) + line.x_for_index(1), y),
            point(bounds.left() + px(12.) + line.x_for_index(5), y),
        )
    });
    cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.buffer().selection(), 1..5);
        assert!(!view.dragging);
    });
}

#[gpui::test]
fn end_navigation_keeps_crlf_whole_before_grapheme_backspace(cx: &mut TestAppContext) {
    let (_directory, _project, editor, cx) = file_editor(cx, "a🌱\r\nsecond\r\n");
    // Regression: End must not place the caret between CR and LF.
    cx.simulate_keystrokes("end backspace");
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.buffer().text(), "a\r\nsecond\r\n");
        assert_eq!(view.buffer().selection(), 1..1);
    });
}

#[gpui::test]
fn regression_backspace_and_delete_remove_a_selection_made_leftwards(cx: &mut TestAppContext) {
    // With the caret at the start of a selection, both keys used to delete nothing.
    let (editor, cx) = prompt(cx);
    cx.simulate_input("abcdef");
    cx.simulate_keystrokes("shift-left shift-left backspace");
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.buffer().text(), "abcd");
        assert_eq!(view.buffer().selection(), 4..4);
    });
    cx.simulate_keystrokes("shift-left shift-left delete");
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.buffer().text(), "ab");
        assert_eq!(view.buffer().selection(), 2..2);
    });
}

#[gpui::test]
fn regression_up_and_down_never_land_between_cr_and_lf(cx: &mut TestAppContext) {
    let (_directory, _project, editor, cx) = file_editor(cx, "ab\r\nlonger line\r\n");
    // From the end of the long line, Up lands at the end of "ab", before its CR.
    cx.simulate_keystrokes("down end up");
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.buffer().selection(), 2..2);
    });
    cx.simulate_keystrokes("backspace");
    update(&editor, cx, |view, _, _| {
        assert_eq!(view.buffer().text(), "a\r\nlonger line\r\n");
    });
}
