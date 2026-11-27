// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 20:07:19.921743
//+ Revised: 	2026/11/24 11:25:47.560888
// -----------------------------------------------------------------------------

//! A prompt taller than its view keeps the caret in sight, and leaves the wheel alone otherwise.

use super::*;
use crate::editor::paint::{Geometry, Gutter};

/// How many rows the tall prompt holds; far more than any window is tall.
const ROWS: usize = 400;

/// A prompt of [`ROWS`] short rows, the caret after the last, and the height of one row.
fn tall_prompt(cx: &mut TestAppContext) -> (Entity<TextEditor>, &mut VisualTestContext, f32) {
    let (editor, cx) = prompt(cx);
    update(&editor, cx, |view, _, cx| {
        view.replace(0..0, &"row\n".repeat(ROWS), cx);
    });
    cx.run_until_parked();
    (editor, cx, Geometry::current(Gutter::Hidden).line)
}

/// How far the view is scrolled down, in pixels.
fn scrolled(editor: &Entity<TextEditor>, cx: &mut VisualTestContext) -> f32 {
    update(editor, cx, |view, _, _| -f32::from(view.scroll.offset().y))
}

/// Put the caret at the start of the text and let the view follow it.
fn caret_to_start(editor: &Entity<TextEditor>, cx: &mut VisualTestContext) {
    update(editor, cx, |view, _, cx| view.select(0..0, cx));
    cx.run_until_parked();
}

/// Scroll the view to `down` pixels from the top without moving the caret.
fn scroll_to(editor: &Entity<TextEditor>, cx: &mut VisualTestContext, down: f32) {
    update(editor, cx, |view, _, cx| {
        view.scroll.set_offset(point(px(0.), px(-down)));
        cx.notify();
    });
    cx.run_until_parked();
}

#[gpui::test]
fn the_view_scrolls_to_a_caret_below_it(cx: &mut TestAppContext) {
    let (editor, cx, line) = tall_prompt(cx);

    let (caret, end, viewport) = update(&editor, cx, |view, _, _| {
        let viewport = f32::from(view.scroll.bounds().size.height);
        (view.caret(), view.buffer().text().len(), viewport)
    });
    let scrolled = scrolled(&editor, cx);

    assert_eq!(caret, end);
    assert!(
        viewport > 0. && viewport < ROWS as f32 * line,
        "the text overflows"
    );
    // The caret is on the last row (401, empty); typing there used to happen out of sight.
    let caret_top = ROWS as f32 * line;
    assert!(
        scrolled > 0. && caret_top >= scrolled && caret_top + line <= scrolled + viewport,
        "row at {caret_top} is outside {scrolled}..{}",
        scrolled + viewport
    );
}

#[gpui::test]
fn moving_the_caret_to_the_start_scrolls_back_to_the_top(cx: &mut TestAppContext) {
    let (editor, cx, _) = tall_prompt(cx);

    caret_to_start(&editor, cx);

    assert_eq!(scrolled(&editor, cx), 0.);
}

#[gpui::test]
fn scrolling_away_from_a_still_caret_is_left_alone(cx: &mut TestAppContext) {
    let (editor, cx, line) = tall_prompt(cx);
    caret_to_start(&editor, cx);

    scroll_to(&editor, cx, 10. * line);

    assert_eq!(scrolled(&editor, cx), 10. * line);
}

#[gpui::test]
fn the_next_key_brings_the_caret_back_into_view(cx: &mut TestAppContext) {
    let (editor, cx, line) = tall_prompt(cx);
    caret_to_start(&editor, cx);
    scroll_to(&editor, cx, 10. * line);

    cx.simulate_keystrokes("right");
    cx.run_until_parked();

    assert_eq!(scrolled(&editor, cx), 0.);
}

#[gpui::test]
fn regression_text_scrolled_to_is_drawn_at_once(cx: &mut TestAppContext) {
    // The frame that scrolled to the caret asked for another while it was being drawn, which gpui
    // leaves until something else draws: the lines scrolled to were missing until then.
    let directory = TempDir::new().unwrap();
    fs::write(
        directory.path().join("file.txt"),
        "row
"
        .repeat(ROWS),
    )
    .unwrap();
    let project = Project::open(directory.path()).unwrap();
    let file = project.read_file(Path::new("file.txt")).unwrap();
    let (editor, cx) = cx.add_window_view(|_, cx| TextEditor::file(file, Default::default(), cx));
    cx.run_until_parked();

    update(&editor, cx, |view, _, cx| {
        let end = view.buffer().text().len();
        view.select(end..end, cx);
    });
    cx.run_until_parked();

    update(&editor, cx, |view, _, _| {
        let last = view.lines.last().unwrap();
        assert!(last.shaped.is_some(), "the line of the caret is on screen");
    });
}
