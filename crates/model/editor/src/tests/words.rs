// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:50.975042
//+ Revised: 	2026/11/24 07:47:46.792840
// -----------------------------------------------------------------------------

//! Moving by words and selecting one.

use crate::{word_at, word_left, word_right};

#[test]
fn unit_word_right_skips_space_then_one_run() {
    let text = "let total_1 = a.b();";
    assert_eq!(word_right(text, 0), 3);
    assert_eq!(word_right(text, 3), 11);
    assert_eq!(word_right(text, 11), 13);
    assert_eq!(word_right(text, 15), 16, "a punctuation run is one word");
    assert_eq!(word_right(text, 17), 20, "`();` is one run");
    assert_eq!(word_right(text, 20), 20);
}

#[test]
fn unit_word_left_mirrors_word_right() {
    let text = "let total_1 = a.b();";
    assert_eq!(word_left(text, 20), 17);
    assert_eq!(word_left(text, 13), 12);
    assert_eq!(word_left(text, 11), 4);
    assert_eq!(word_left(text, 3), 0);
    assert_eq!(word_left(text, 0), 0);
}

#[test]
fn unit_words_cross_lines_and_unicode_letters() {
    let text = "año\n  über";
    assert_eq!(word_right(text, 0), "año".len());
    assert_eq!(
        word_right(text, "año".len()),
        text.len(),
        "newline and indent are skipped"
    );
    assert_eq!(word_left(text, text.len()), "año\n  ".len());
    assert_eq!(word_left(text, "año\n  ".len()), 0);
}

#[test]
fn unit_word_at_selects_the_run_under_the_cursor() {
    let text = "fn main() {}";
    assert_eq!(word_at(text, 4), 3..7);
    assert_eq!(word_at(text, 7), 7..9, "punctuation run");
    assert_eq!(word_at(text, 2), 0..2, "at a word's end, the word before");
    assert_eq!(word_at("", 0), 0..0);
    assert_eq!(word_at("a   b", 2), 1..4, "inside spaces, the spaces");
}
