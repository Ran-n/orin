// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:42.026803
//+ Revised: 	2026/11/18 20:33:22.499108
// -----------------------------------------------------------------------------

//! A prompt that wraps: its drawn rows, and moving and clicking by them.

use super::*;
use std::ops::Range;

/// A prompt holding one line far wider than any window, and that line's text.
pub(super) fn wrapped_prompt(
    cx: &mut TestAppContext,
) -> (Entity<TextEditor>, &mut VisualTestContext, String) {
    let (editor, cx) = prompt(cx);
    // Far wider than any window: a prompt used to scroll sideways instead of wrapping.
    let text = "intention ".repeat(80).trim_end().to_owned();
    cx.simulate_input(&text);
    cx.run_until_parked();
    (editor, cx, text)
}

/// Where the caret's end of the selection is.
fn selection_end(editor: &Entity<TextEditor>, cx: &mut VisualTestContext) -> usize {
    update(editor, cx, |view, _, _| view.buffer().selection().end)
}

/// The byte ranges of the first line's drawn rows.
pub(super) fn first_line_rows(
    editor: &Entity<TextEditor>,
    cx: &mut VisualTestContext,
) -> Vec<Range<usize>> {
    update(editor, cx, |view, _, _| view.lines[0].row_ranges())
}

/// `ranges` cover `0..len` exactly, in order, with no gap or overlap.
fn assert_rows_cover(ranges: &[Range<usize>], len: usize) {
    assert_eq!(ranges.first().unwrap().start, 0);
    assert_eq!(ranges.last().unwrap().end, len);
    assert!(ranges.windows(2).all(|pair| pair[0].end == pair[1].start));
}

#[gpui::test]
fn a_long_prompt_line_is_drawn_on_several_rows(cx: &mut TestAppContext) {
    let (editor, cx, text) = wrapped_prompt(cx);

    update(&editor, cx, |view, _, _| {
        assert_eq!(view.lines.len(), 1, "still one line of text");
        let line = &view.lines[0];
        assert!(line.rows > 1, "the long line is drawn on several rows");
        assert!(line.wrapped.is_some() && line.shaped.is_none());
        assert_eq!(view.visual_rows, line.rows);
        assert_eq!(view.buffer().selection(), text.len()..text.len());
    });
}

#[gpui::test]
fn the_drawn_rows_cover_the_wrapped_line_exactly(cx: &mut TestAppContext) {
    let (editor, cx, text) = wrapped_prompt(cx);

    let ranges = first_line_rows(&editor, cx);

    let rows = update(&editor, cx, |view, _, _| view.lines[0].rows);
    assert_eq!(ranges.len(), rows);
    assert_rows_cover(&ranges, text.len());
}

#[gpui::test]
fn up_and_down_move_one_drawn_row_within_the_line(cx: &mut TestAppContext) {
    let (editor, cx, text) = wrapped_prompt(cx);

    cx.simulate_keystrokes("up");
    let above = selection_end(&editor, cx);
    cx.simulate_keystrokes("down");
    let below = selection_end(&editor, cx);

    // Up stays in the same line, not at the start of the text.
    assert!(above > 0 && above < text.len(), "up landed at {above}");
    assert!(below > above, "down returned to a later row");
}

#[gpui::test]
fn up_on_the_first_drawn_row_goes_nowhere(cx: &mut TestAppContext) {
    let (editor, cx, _) = wrapped_prompt(cx);
    let rows = first_line_rows(&editor, cx);
    for _ in 0..rows.len() + 2 {
        cx.simulate_keystrokes("up");
    }
    let top = selection_end(&editor, cx);

    cx.simulate_keystrokes("up");

    assert!(
        rows[0].contains(&top) || top == 0,
        "{top} is not on the first row"
    );
    assert_eq!(selection_end(&editor, cx), top);
}

#[gpui::test]
fn a_click_on_the_second_drawn_row_lands_in_its_text(cx: &mut TestAppContext) {
    let (editor, cx, _) = wrapped_prompt(cx);
    let second = first_line_rows(&editor, cx)[1].clone();

    let clicked = update(&editor, cx, |view, _, _| {
        view.offset_at_row(1, px(1.)).unwrap()
    });

    assert!(
        second.contains(&clicked) || clicked == second.start,
        "{clicked} is outside {second:?}"
    );
}

#[gpui::test]
fn the_first_row_starts_the_text_and_rows_below_it_have_no_offset(cx: &mut TestAppContext) {
    let (editor, cx, _) = wrapped_prompt(cx);
    let rows = first_line_rows(&editor, cx).len();

    let (first, below) = update(&editor, cx, |view, _, _| {
        (
            view.offset_at_row(0, px(0.)),
            view.offset_at_row(rows + 5, px(0.)),
        )
    });

    assert_eq!(first, Some(0));
    assert_eq!(below, None, "below the text");
}

#[gpui::test]
fn a_typed_line_break_starts_after_the_wrapped_rows(cx: &mut TestAppContext) {
    let (editor, cx, text) = wrapped_prompt(cx);
    update(&editor, cx, |view, _, cx| {
        view.select(text.len()..text.len(), cx)
    });

    cx.simulate_keystrokes("shift-enter");
    cx.simulate_input("next");
    cx.run_until_parked();

    update(&editor, cx, |view, _, _| {
        assert_eq!(view.lines.len(), 2);
        assert_eq!(view.lines[1].row, view.lines[0].rows);
        assert_eq!(view.visual_rows, view.lines[0].rows + 1);
    });
}
