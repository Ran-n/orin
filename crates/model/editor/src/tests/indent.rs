// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:50.624375
//+ Revised: 	2026/11/24 07:47:46.276417
// -----------------------------------------------------------------------------

//! Indenting and outdenting lines, and the indent a new line starts with.

use super::{parse, shown};
use crate::{indent_lines, indent_unit, new_line_indent, outdent_lines};

#[test]
fn unit_indent_unit_follows_the_file() {
    assert_eq!(indent_unit("a\n    b\n"), "    ");
    assert_eq!(indent_unit("a\n\tb\n\tc\n    d"), "\t");
    assert_eq!(indent_unit("a\n\tb\n    c\n    d"), "    ", "most lines");
    assert_eq!(indent_unit(""), "    ");
}

#[test]
fn unit_indent_lines_prefixes_every_selected_line() {
    let (text, selection) = parse("[a\nb]\nc");
    assert_eq!(
        shown(&text, &indent_lines(&text, &selection, "    ")),
        "    [a\n    b]\nc"
    );
    let (text, selection) = parse("[a\r\nb]");
    assert_eq!(
        shown(&text, &indent_lines(&text, &selection, "\t")),
        "\t[a\r\n\tb]"
    );
}

#[test]
fn unit_outdent_lines_takes_off_one_level_or_what_there_is() {
    let (text, selection) = parse("        a|\n  b");
    assert_eq!(
        shown(&text, &outdent_lines(&text, &selection)),
        "    a|\n  b"
    );
    let (text, selection) = parse("[  a\n\tb\nc]");
    assert_eq!(shown(&text, &outdent_lines(&text, &selection)), "[a\nb\nc]");
}

#[test]
fn unit_new_line_keeps_indent_and_adds_a_level_after_an_opener() {
    assert_eq!(new_line_indent("    let x = 1;", 14, "    "), "    ");
    assert_eq!(new_line_indent("fn main() {", 11, "    "), "    ");
    assert_eq!(new_line_indent("\tif x:", 6, "\t"), "\t\t");
    assert_eq!(new_line_indent("call(", 5, "    "), "    ");
    assert_eq!(new_line_indent("", 0, "    "), "");
}

#[test]
fn unit_outdenting_keeps_a_cursor_inside_the_indentation_on_its_line() {
    let (text, selection) = parse("a\n  |  b");
    assert_eq!(shown(&text, &outdent_lines(&text, &selection)), "a\n|b");
}
