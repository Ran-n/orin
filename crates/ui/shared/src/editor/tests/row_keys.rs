// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 20:33:22.407757
//+ Revised: 	2026/11/18 20:33:22.407757
// -----------------------------------------------------------------------------

//! Home, End, and Up and Down from a row's start, by drawn row in a wrapped prompt.

use super::wrapping::{first_line_rows, wrapped_prompt};
use super::*;
use crate::editor::WrapSide;
use std::ops::Range;

/// The caret's offset and the drawn row it is on.
fn caret_row(editor: &Entity<TextEditor>, cx: &mut VisualTestContext) -> (usize, Option<usize>) {
    update(editor, cx, |view, _, _| {
        let cursor = view.caret();
        (cursor, view.drawn_row(cursor).map(|(row, _)| row))
    })
}

/// The wrapped prompt's drawn rows, at least three of them, so it has a row in the middle.
fn several_rows(editor: &Entity<TextEditor>, cx: &mut VisualTestContext) -> Vec<Range<usize>> {
    let ranges = first_line_rows(editor, cx);
    assert!(ranges.len() >= 3, "the text wraps onto several rows");
    ranges
}

#[gpui::test]
fn home_on_the_last_row_goes_to_its_start_and_stays_there(cx: &mut TestAppContext) {
    let (editor, cx, _) = wrapped_prompt(cx);
    let ranges = several_rows(&editor, cx);
    let last = ranges.len() - 1;

    cx.simulate_keystrokes("home");
    let first_press = caret_row(&editor, cx);
    cx.simulate_keystrokes("home");

    // Not the start of the whole line; and though that offset is also where the row above ends,
    // the caret is drawn on the row it was sent to.
    assert_eq!(first_press, (ranges[last].start, Some(last)));
    assert_eq!(caret_row(&editor, cx), (ranges[last].start, Some(last)));
}

#[gpui::test]
fn end_after_home_returns_to_the_end_of_the_last_row(cx: &mut TestAppContext) {
    let (editor, cx, text) = wrapped_prompt(cx);
    let last = several_rows(&editor, cx).len() - 1;

    cx.simulate_keystrokes("home end");

    assert_eq!(caret_row(&editor, cx), (text.len(), Some(last)));
}

#[gpui::test]
fn end_and_home_in_a_middle_row_stop_at_its_edges(cx: &mut TestAppContext) {
    let (editor, cx, _) = wrapped_prompt(cx);
    let ranges = several_rows(&editor, cx);
    let middle = ranges.len() - 2;

    cx.simulate_keystrokes("up");
    let (_, row) = caret_row(&editor, cx);
    cx.simulate_keystrokes("end");
    let at_end = caret_row(&editor, cx);
    cx.simulate_keystrokes("home");

    assert_eq!(row, Some(middle));
    assert_eq!(at_end, (ranges[middle].end, Some(middle)));
    assert_eq!(caret_row(&editor, cx), (ranges[middle].start, Some(middle)));
}

#[gpui::test]
fn down_from_a_rows_start_lands_on_the_next_rows_start(cx: &mut TestAppContext) {
    let (editor, cx, _) = wrapped_prompt(cx);
    let ranges = several_rows(&editor, cx);
    let last = ranges.len() - 1;

    cx.simulate_keystrokes("up home down");

    // Not the end of the row it left.
    assert_eq!(caret_row(&editor, cx), (ranges[last].start, Some(last)));
}

#[gpui::test]
fn shift_home_selects_back_to_the_start_of_the_row_only(cx: &mut TestAppContext) {
    let (editor, cx, text) = wrapped_prompt(cx);
    let ranges = several_rows(&editor, cx);
    let last = ranges.len() - 1;

    cx.simulate_keystrokes("end shift-home");

    let selection = update(&editor, cx, |view, _, _| view.buffer().selection());
    assert_eq!(selection, ranges[last].start..text.len());
}

#[gpui::test]
fn typing_ends_the_row_start_placement(cx: &mut TestAppContext) {
    let (editor, cx, _) = wrapped_prompt(cx);
    cx.simulate_keystrokes("home");

    cx.simulate_input("x");

    // The caret follows the text again.
    let side = update(&editor, cx, |view, _, _| view.wrap_side);
    assert_eq!(side, WrapSide::RowEnd);
}

#[gpui::test]
fn home_on_the_first_row_goes_to_the_start_of_the_text(cx: &mut TestAppContext) {
    let (editor, cx, _) = wrapped_prompt(cx);
    for _ in 0..several_rows(&editor, cx).len() {
        cx.simulate_keystrokes("up");
    }

    cx.simulate_keystrokes("home");

    assert_eq!(caret_row(&editor, cx), (0, Some(0)));
}
