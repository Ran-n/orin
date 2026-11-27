// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:50.355166
//+ Revised: 	2026/11/26 15:30:43.081311
// -----------------------------------------------------------------------------

//! Toggling line and block comments.

use super::{parse, shown};
use crate::{CommentToken, comment_token, toggle_comment};

const SLASHES: CommentToken = CommentToken::Line("//");

fn toggled(marked: &str, token: CommentToken) -> String {
    let (text, selection) = parse(marked);
    shown(&text, &toggle_comment(&text, &selection, token))
}

#[test]
fn unit_comment_token_by_language_or_extension() {
    assert_eq!(comment_token("Rust"), Some(SLASHES));
    assert_eq!(comment_token("py"), Some(CommentToken::Line("#")));
    assert_eq!(comment_token("SQL"), Some(CommentToken::Line("--")));
    assert_eq!(
        comment_token("Markdown"),
        Some(CommentToken::Wrap("<!--", "-->"))
    );
    assert_eq!(comment_token("Brainfuck"), None);
}

#[test]
fn unit_toggle_comments_at_the_smallest_indent_then_uncomments() {
    assert_eq!(
        toggled("[    a\n        b]", SLASHES),
        "[    // a\n    //     b]"
    );
    assert_eq!(
        toggled("[    // a\n    //     b]", SLASHES),
        "[    a\n        b]"
    );
    assert_eq!(toggled("x = |1", CommentToken::Line("#")), "# x = |1");
}

#[test]
fn unit_mixed_lines_are_all_commented_and_blank_lines_left_alone() {
    assert_eq!(toggled("[// a\n\nb]", SLASHES), "[// // a\n\n// b]");
}

#[test]
fn unit_wrapping_tokens_go_around_each_line() {
    let markup = CommentToken::Wrap("<!--", "-->");
    assert_eq!(toggled("# Ti|tle", markup), "<!-- # Ti|tle -->");
    assert_eq!(toggled("<!-- # Ti|tle -->", markup), "# Ti|tle");
}

#[test]
fn unit_toggle_keeps_crlf() {
    assert_eq!(toggled("[a\r\nb]", SLASHES), "[// a\r\n// b]");
}

#[test]
fn unit_a_half_written_wrapping_comment_is_wrapped_not_unwrapped() {
    let markup = CommentToken::Wrap("<!--", "-->");
    assert_eq!(toggled("<!-- a|", markup), "<!-- <!-- a| -->");
    assert_eq!(toggled("a| -->", markup), "<!-- a| --> -->");
}

const MARKUP: CommentToken = CommentToken::Wrap("<!--", "-->");

#[test]
fn regression_uncommenting_a_wrapped_line_keeps_the_caret_in_its_text() {
    // The removed closing token wasn't counted: the caret was put past the text, which refused
    // the command, or on the next line, or inside one of its characters.
    assert_eq!(toggled("<!-- a -->|", MARKUP), "a|");
    assert_eq!(toggled("<!-- a -->|\nbcd", MARKUP), "a|\nbcd");
    assert_eq!(toggled("<!-- a -->|\néé", MARKUP), "a|\néé");
    assert_eq!(toggled("<!-- a --|>\nbcd", MARKUP), "a|\nbcd");
}

#[test]
fn regression_uncommenting_a_line_commented_twice_moves_the_caret_with_its_text() {
    // What stayed still began with a comment token, so the caret was thought not to move.
    assert_eq!(toggled("// // a|b", SLASHES), "// a|b");
    assert_eq!(toggled("// // a|é", SLASHES), "// a|é");
}

#[test]
fn unit_a_line_whose_comment_cant_be_opened_keeps_the_caret() {
    assert_eq!(toggled("<!-->|", MARKUP), "<!-->|");
}

proptest::proptest! {
    #[test]
    fn property_toggling_leaves_the_caret_on_a_character_of_its_own_line(
        line in "[ \t]{0,3}(// |<!-- ?)?[aé \u{3000}]{0,4}( ?-->)?",
        at in 0_usize..32,
        wrapped in proptest::bool::ANY,
    ) {
        let text = format!("{line}\né");
        let caret = text.floor_char_boundary(at.min(line.len()));
        let token = if wrapped { MARKUP } else { SLASHES };
        let edit = toggle_comment(&text, &(caret..caret), token);
        let changed = edit.applied_to(&text);
        proptest::prop_assert!(changed.is_char_boundary(edit.selection.start));
        proptest::prop_assert!(!changed[..edit.selection.start].contains('\n'));
    }
}

#[test]
fn regression_a_caret_in_the_indentation_stays_where_it_is() {
    // It moved by the token's width though the token went in after it, past the indentation.
    assert_eq!(toggled("  |      b", SLASHES), "  |      // b");
    assert_eq!(toggled("  |  // a", SLASHES), "  |  a");
    assert_eq!(
        toggled("    b|", SLASHES),
        "    // b|",
        "after the text it still moves"
    );
}
