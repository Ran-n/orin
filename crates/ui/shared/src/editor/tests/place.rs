// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:47.497553
//+ Revised: 	2026/11/25 19:51:07.722736
// -----------------------------------------------------------------------------

//! The line a file is shown from: where it opens, what wins over it, and what is reported of it.

use super::*;
use crate::{
    drawn_scale::DrawnScale,
    editor::paint::{Geometry, Gutter},
    theme,
};

/// Far more lines than the window shows.
const ROWS: usize = 400;

/// A file of `rows` short lines that opens at `line`, with the caret where `caret` says.
fn opened_at(
    (rows, line): (usize, usize),
    caret: usize,
    cx: &mut TestAppContext,
) -> (TempDir, Entity<TextEditor>, &mut VisualTestContext) {
    let directory = TempDir::new().unwrap();
    fs::write(directory.path().join("file.txt"), "row\n".repeat(rows)).unwrap();
    let project = Project::open(directory.path()).unwrap();
    let file = project.read_file(Path::new("file.txt")).unwrap();
    let (editor, cx) = cx.add_window_view(|_, cx| {
        let mut editor = TextEditor::file(file, Default::default(), cx);
        editor.open_at_line(line);
        assert_eq!(editor.first_visible_line(), None, "not laid out yet");
        editor.select(caret..caret, cx);
        editor
    });
    cx.run_until_parked();
    (directory, editor, cx)
}

fn first_line(editor: &Entity<TextEditor>, cx: &mut VisualTestContext) -> Option<usize> {
    update(editor, cx, |view, _, _| view.first_visible_line())
}

#[gpui::test]
fn component_a_file_opens_at_the_line_it_is_given(cx: &mut TestAppContext) {
    let (_folder, editor, cx) = opened_at((ROWS, 120), 0, cx);
    assert_eq!(first_line(&editor, cx), Some(120));
    update(&editor, cx, |view, _, _| {
        assert!(view.lines[120].shaped.is_some(), "and is drawn there");
        assert_eq!(view.caret(), 0, "the caret stays where it was");
    });
}

#[gpui::test]
fn component_a_file_opens_at_its_top_over_a_caret_further_down(cx: &mut TestAppContext) {
    let directory = TempDir::new().unwrap();
    fs::write(directory.path().join("file.txt"), "row\n".repeat(ROWS)).unwrap();
    let project = Project::open(directory.path()).unwrap();
    let file = project.read_file(Path::new("file.txt")).unwrap();
    let (editor, cx) = cx.add_window_view(|_, cx| {
        let mut editor = TextEditor::file(file, Default::default(), cx);
        editor.select(1_200..1_200, cx);
        editor.open_at_line(0);
        editor
    });
    cx.run_until_parked();
    assert_eq!(first_line(&editor, cx), Some(0));
}

#[gpui::test]
fn component_a_file_that_shrank_shows_its_end(cx: &mut TestAppContext) {
    let (_folder, editor, cx) = opened_at((ROWS, 9_999), 0, cx);
    let first = first_line(&editor, cx).unwrap();
    update(&editor, cx, |view, _, _| {
        assert!(first < ROWS, "{first}");
        let last = view.lines.last().unwrap();
        assert!(last.shaped.is_some(), "the last line is on screen");
    });
}

#[gpui::test]
fn component_a_caret_moved_before_the_first_layout_wins(cx: &mut TestAppContext) {
    let (_folder, editor, cx) = opened_at((ROWS, 300), 8, cx);
    assert_eq!(first_line(&editor, cx), Some(0), "the caret's line shows");
}

#[gpui::test]
fn component_a_caret_moved_later_is_followed(cx: &mut TestAppContext) {
    let (_folder, editor, cx) = opened_at((ROWS, 300), 0, cx);
    assert_eq!(first_line(&editor, cx), Some(300));
    update(&editor, cx, |view, _, cx| view.select(40..40, cx));
    cx.run_until_parked();
    assert_eq!(first_line(&editor, cx), Some(10));
}

#[gpui::test]
fn component_a_line_mostly_scrolled_away_is_still_the_first(cx: &mut TestAppContext) {
    let (_folder, editor, cx) = opened_at((ROWS, 5), 0, cx);
    let line = Geometry::current(Gutter::Hidden).line;
    update(&editor, cx, |view, _, _| {
        view.scroll.set_offset(point(px(0.), px(-5.9 * line)));
    });
    assert_eq!(first_line(&editor, cx), Some(5));
}

#[gpui::test]
fn regression_a_new_text_size_keeps_the_line(cx: &mut TestAppContext) {
    // The rows grew under an offset in pixels, so a line far above came first.
    let (_folder, editor, cx) = opened_at((ROWS, 120), 0, cx);
    update(&editor, cx, |view, _, cx| {
        // As if it had been drawn at half the size, where the same offset is twice as many lines.
        view.drawn_scale = DrawnScale::at(theme::scale() / 2.);
        assert_eq!(view.first_visible_line(), Some(240));
        cx.notify();
    });
    cx.run_until_parked();
    assert_eq!(first_line(&editor, cx), Some(240));
}
