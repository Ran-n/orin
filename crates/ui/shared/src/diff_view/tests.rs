// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 12:38:27.606631
//+ Revised: 	2026/11/25 19:51:06.114091
// -----------------------------------------------------------------------------

//! Splitting a diff into lines once: each line's kind, and ranges that cover the text exactly.

use super::list::{DiffList, LineKind, split_lines};
use crate::drawn_scale::DrawnScale;
use gpui::{
    Bounds, Context, IntoElement, Pixels, Render, ScrollDelta, ScrollWheelEvent, TestAppContext,
    VisualTestContext, Window, div, point, prelude::*, px, size,
};

#[test]
fn unit_each_line_kind_is_recognised() {
    let cases = [
        ("+++ a", LineKind::FileHeader),
        ("--- b", LineKind::FileHeader),
        ("+x", LineKind::Added),
        ("-y", LineKind::Removed),
        ("@@ -1 +1 @@", LineKind::Hunk),
        (" z", LineKind::Context),
        ("", LineKind::Context),
    ];
    for (line, kind) in cases {
        assert_eq!(LineKind::of(line), kind, "{line:?}");
    }
}

#[test]
fn unit_the_ranges_cover_the_text_as_lines_splits_it() {
    for text in ["+a\n-b\n\n c", "+a\r\n-b\r\n", "", "\n\n", "only"] {
        let lines = split_lines(text);
        let cut: Vec<&str> = lines.iter().map(|line| &text[line.range.clone()]).collect();
        assert_eq!(cut, text.lines().collect::<Vec<_>>(), "{text:?}");
        let ends_before_next = lines
            .windows(2)
            .all(|pair| pair[0].range.end < pair[1].range.start);
        assert!(ends_before_next, "{text:?}");
    }
}

#[test]
fn unit_a_refresh_keeps_the_lines_new_and_the_scroll_where_it_was() {
    let mut list = DiffList::default();
    list.show("+one\n-two".into());
    assert_eq!(list.lines().len(), 2);
    list.show("+one".into());
    assert_eq!(list.lines().len(), 1);
    assert_eq!(list.lines()[0].kind, LineKind::Added);
}

#[test]
fn unit_diff_lines_carry_their_old_and_new_numbers() {
    let text = "--- a/x\n+++ b/x\n@@ -3,3 +3,4 @@\n keep\n-gone\n+new\n+more\n tail";
    let numbers: Vec<(Option<u32>, Option<u32>)> = split_lines(text)
        .iter()
        .map(|line| (line.old, line.new))
        .collect();
    assert_eq!(
        numbers,
        [
            (None, None),
            (None, None),
            (None, None),
            (Some(3), Some(3)),
            (Some(4), None),
            (None, Some(4)),
            (None, Some(5)),
            (Some(5), Some(6)),
        ]
    );
    let plain = split_lines("not a diff\nat all");
    assert!(
        plain
            .iter()
            .all(|line| line.old.is_none() && line.new.is_none())
    );
}

#[test]
fn unit_a_hunk_header_without_counts_still_starts_the_numbers() {
    use super::numbers::Hunk;
    let mut one = Hunk::starting("@@ -1 +1 @@").unwrap();
    assert_eq!(one.line("-a"), Some((LineKind::Removed, (Some(1), None))));
    assert_eq!(one.line("+b"), Some((LineKind::Added, (None, Some(1)))));
    assert_eq!(one.line(" c"), None, "one line each");
    let mut named = Hunk::starting("@@ -10,2 +12,3 @@ fn main()").unwrap();
    let context = (LineKind::Context, (Some(10), Some(12)));
    assert_eq!(named.line(" x"), Some(context));
    assert_eq!(Hunk::starting("@@ broken @@"), None);
    assert_eq!(Hunk::starting("@@@ -1,2 -1,2 +1,3 @@@"), None);
}

/// Each line's kind, and its old and new numbers (0 for none).
fn read(text: &str) -> Vec<(LineKind, u32, u32)> {
    let number = Option::unwrap_or_default;
    split_lines(text)
        .iter()
        .map(|line| (line.kind, number(line.old), number(line.new)))
        .collect()
}

#[test]
fn regression_changed_lines_that_look_like_file_names_are_changed_lines() {
    // "-- sql comment" removed and "++ counter" added read as the names of the compared files.
    let text = "--- a/x.sql\n+++ b/x.sql\n@@ -1,2 +1,2 @@\n--- sql comment\n+++ counter\n same\n--- a/y\n+++ b/y";
    assert_eq!(
        read(text),
        [
            (LineKind::FileHeader, 0, 0),
            (LineKind::FileHeader, 0, 0),
            (LineKind::Hunk, 0, 0),
            (LineKind::Removed, 1, 0),
            (LineKind::Added, 0, 1),
            (LineKind::Context, 2, 2),
            (LineKind::FileHeader, 0, 0),
            (LineKind::FileHeader, 0, 0),
        ]
    );
}

#[test]
fn regression_a_missing_final_newline_and_the_next_file_take_no_number() {
    let text = "@@ -1 +1 @@\n-a\n\\ No newline at end of file\n+b\n\\ No newline at end of file\ndiff --git a/y b/y\nindex 1..2\n@@ -7 +7 @@\n+c";
    assert_eq!(
        read(text),
        [
            (LineKind::Hunk, 0, 0),
            (LineKind::Removed, 1, 0),
            (LineKind::Note, 0, 0),
            (LineKind::Added, 0, 1),
            (LineKind::Note, 0, 0),
            (LineKind::Context, 0, 0),
            (LineKind::Context, 0, 0),
            (LineKind::Hunk, 0, 0),
            (LineKind::Added, 0, 7),
        ]
    );
}

#[test]
fn unit_a_hunk_cut_short_ends_where_the_next_begins() {
    let text = "@@ -1,9 +1,9 @@\n a\n@@ -20 +20 @@\n-b\n+c";
    let numbers: Vec<_> = read(text).iter().map(|line| (line.1, line.2)).collect();
    assert_eq!(numbers, [(0, 0), (1, 1), (0, 0), (20, 0), (0, 20)]);
}

#[test]
fn regression_a_new_file_is_shown_as_it_is() {
    // A Markdown list in an untracked file was drawn as removed lines.
    let mut list = DiffList::default();
    list.show_plain("- one\n+ two\n@@ three".into());
    assert_eq!(list.lines().len(), 3);
    assert!(
        list.lines()
            .iter()
            .all(|line| line.kind == LineKind::Context && line.old.is_none())
    );
}

/// Draws a diff alone in a window.
struct Host(DiffList);

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .child(self.0.render("diff-under-test").size_full())
    }
}

/// `lines` as a drawn diff.
fn drawn<'a>(lines: &[String], cx: &'a mut TestAppContext) -> &'a mut VisualTestContext {
    let mut list = DiffList::default();
    list.show(lines.join("\n").into());
    let (_, cx) = cx.add_window_view(|_, _| Host(list));
    cx.simulate_resize(size(px(400.), px(300.)));
    cx.run_until_parked();
    cx
}

/// Where the text of the line that starts at `start` is drawn.
fn text_of(start: usize, cx: &mut VisualTestContext) -> Bounds<Pixels> {
    let bounds = cx.debug_bounds(format!("diff-text-{start}").leak());
    bounds.expect("the line is drawn")
}

/// How far a wheel turned as far as it goes moves the diff of `lines` sideways.
fn moved_sideways(lines: &[String], cx: &mut TestAppContext) -> Pixels {
    let cx = drawn(lines, cx);
    let before = text_of(0, cx).left();
    cx.simulate_event(ScrollWheelEvent {
        position: point(px(100.), px(10.)),
        delta: ScrollDelta::Pixels(point(px(-10_000.), px(0.))),
        ..ScrollWheelEvent::default()
    });
    cx.run_until_parked();
    before - text_of(0, cx).left()
}

#[gpui::test]
fn regression_a_huge_line_is_drawn_only_to_the_limit(cx: &mut TestAppContext) {
    // All of a minified line was shaped for every frame that showed it.
    let lines = [2, 3].map(|times| "x".repeat(orin_syntax::MAX_LINE * times));
    let second = lines[0].len() + 1;
    let cx = drawn(&lines, cx);
    let (first, second) = (text_of(0, cx), text_of(second, cx));
    assert!(first.size.width > px(400.), "{first:?}");
    assert_eq!(first.size.width, second.size.width, "cut at the same place");
}

#[gpui::test]
fn regression_a_diff_scrolls_to_the_end_of_its_widest_line(cx: &mut TestAppContext) {
    // The line with the most characters set the width: the end of one with fewer but wider
    // characters couldn't be reached.
    let (narrow, wide) = ("a".repeat(120), "🌱".repeat(100));
    let alone = moved_sideways(std::slice::from_ref(&wide), cx);
    assert!(alone > px(0.), "{alone:?}");
    assert_eq!(moved_sideways(&[wide, narrow], cx), alone);
}

#[test]
fn regression_a_new_text_size_keeps_the_diff_on_its_line() {
    // The rows grew under an offset in pixels, so other lines came on screen.
    let mut list = DiffList::default();
    list.show("+one".into());
    list.drawn_scale = DrawnScale::at(crate::theme::scale() / 2.);
    list.scroll_to(100.);
    let _rows = list.render("diff-under-test");
    assert_eq!(list.scroll_position().0, 200.);
}

proptest::proptest! {
    #[test]
    fn property_any_text_is_cut_as_lines_cuts_it(text in "[-+@ ,0-9\\\\a\r\n]{0,80}") {
        let lines = split_lines(&text);
        let cut: Vec<&str> = lines.iter().map(|line| &text[line.range.clone()]).collect();
        proptest::prop_assert_eq!(cut, text.lines().collect::<Vec<_>>());
    }
}
