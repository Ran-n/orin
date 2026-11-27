// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:50.766236
//+ Revised: 	2026/11/25 19:50:53.235476
// -----------------------------------------------------------------------------

//! Moving, copying and deleting whole lines.

use super::{parse, shown};
use crate::{
    LineDirection::{self, Down, Up},
    copy_lines, delete_lines, move_lines,
};

fn moved(marked: &str, direction: LineDirection) -> Option<String> {
    let (text, selection) = parse(marked);
    move_lines(&text, &selection, direction).map(|edit| shown(&text, &edit))
}

#[test]
fn unit_move_lines_swaps_with_the_neighbour_and_keeps_the_cursor_column() {
    assert_eq!(moved("a\nb|b\nc", Up).as_deref(), Some("b|b\na\nc"));
    assert_eq!(moved("a\nb|b\nc", Down).as_deref(), Some("a\nc\nb|b"));
    assert_eq!(moved("a\n[b\nc]\nd", Down).as_deref(), Some("a\nd\n[b\nc]"));
}

#[test]
fn unit_move_lines_stops_at_the_edges() {
    assert_eq!(moved("|a\nb", Up), None);
    assert_eq!(moved("a\nb|", Down), None, "last line without newline");
    assert_eq!(moved("|", Up), None, "empty file");
}

#[test]
fn unit_move_lines_keeps_crlf() {
    assert_eq!(moved("a\r\nb|\r\nc", Down).as_deref(), Some("a\r\nc\r\nb|"));
}

#[test]
fn unit_copy_lines_duplicates_and_follows_down() {
    let (text, selection) = parse("x\nl|ine\ny");
    assert_eq!(
        shown(&text, &copy_lines(&text, &selection, Down)),
        "x\nline\nl|ine\ny"
    );
    assert_eq!(
        shown(&text, &copy_lines(&text, &selection, Up)),
        "x\nl|ine\nline\ny"
    );
}

#[test]
fn unit_delete_lines_removes_the_line_and_its_ending() {
    let (text, selection) = parse("a\nb|b\nc");
    assert_eq!(shown(&text, &delete_lines(&text, &selection)), "a\n|c");
    let (text, selection) = parse("a\nb|");
    assert_eq!(
        shown(&text, &delete_lines(&text, &selection)),
        "|a",
        "last line"
    );
    let (text, selection) = parse("on|ly");
    assert_eq!(shown(&text, &delete_lines(&text, &selection)), "|");
}

#[test]
fn regression_moving_up_past_another_line_ending_keeps_the_cursor_column() {
    // The shift counted the file's line ending instead of the one taken from above the line.
    assert_eq!(
        moved("a\r\nb\n|c", Up).as_deref(),
        Some("a\r\n|c\r\nb"),
        "a shorter ending above"
    );
    assert_eq!(
        moved("a\né\r\nb|b", Up).as_deref(),
        Some("a\nb|b\né"),
        "a longer ending above"
    );
}
