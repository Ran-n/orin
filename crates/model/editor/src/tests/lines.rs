// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:50.696557
//+ Revised: 	2026/11/25 19:50:53.180139
// -----------------------------------------------------------------------------

//! Where lines start and end, and where Home goes.

use super::parse;
use crate::{line_end, line_ending, line_range_of, line_start, smart_home};

#[test]
fn unit_line_bounds_leave_crlf_out() {
    let text = "one\r\ntwo\r\nthree";
    assert_eq!(line_start(text, 6), 5);
    assert_eq!(line_end(text, 5), 8);
    assert_eq!(line_end(text, 10), text.len(), "last line without newline");
    assert_eq!(line_end("", 0), 0);
}

#[test]
fn unit_smart_home_toggles_between_indent_and_column_zero() {
    let text = "a\n    let x;";
    assert_eq!(smart_home(text, 10), 6);
    assert_eq!(smart_home(text, 6), 2);
    assert_eq!(smart_home(text, 2), 6);
    assert_eq!(smart_home("\t\tx", 3), 2, "tabs count as indentation");
}

#[test]
fn unit_line_range_covers_whole_lines_but_not_a_trailing_line_start() {
    let (text, selection) = parse("one\nt[wo\nthr]ee\nfour");
    assert_eq!(&text[line_range_of(&text, &selection)], "two\nthree");
    let (text, selection) = parse("one\n[two\n]three");
    assert_eq!(&text[line_range_of(&text, &selection)], "two");
    let (text, selection) = parse("one\r\n[two\r\n]three");
    assert_eq!(&text[line_range_of(&text, &selection)], "two");
    assert_eq!(line_range_of("", &(0..0)), 0..0);
}

#[test]
fn unit_line_breaks_at_the_edges_of_the_text() {
    assert_eq!(line_end("\nx", 0), 0, "an empty first line");
    assert_eq!(
        line_end("a\r", 0),
        2,
        "a lone carriage return at the end is text"
    );
    assert_eq!(line_ending("\na\r\nb"), "\n", "the first break decides");
    let (text, selection) = parse("one\r\n[two\r\n\r\n]three");
    assert_eq!(&text[line_range_of(&text, &selection)], "two\r\n");
}
