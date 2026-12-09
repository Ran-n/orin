// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:28:01.574891
//+ Revised: 	2026/11/29 23:28:01.574891
// -----------------------------------------------------------------------------

//! The hidden text under the bullets: graphemes, edits, line breaks, the shown text and `Debug`.

use super::{BULLET, Hidden, Reveal};

fn bullets(count: usize) -> usize {
    count * BULLET.len()
}

#[test]
fn unit_each_grapheme_is_one_bullet() {
    let mut hidden = Hidden::default();
    // A letter with a combining accent, and a flag made of two code points.
    hidden.replace(&(0..0), "e\u{301}\u{1F1EA}\u{1F1F8}x");
    assert_eq!(hidden.drawn(), BULLET.repeat(3));
}

#[test]
fn unit_a_shown_field_edits_its_text_directly() {
    let mut hidden = Hidden::default();
    hidden.replace(&(0..0), "abé");
    hidden.reveal = Reveal::Text;
    assert_eq!(hidden.drawn(), "abé");
    assert_eq!(hidden.replace(&(1..2), "XY"), 3);
    assert_eq!(hidden.text, "aXYé");
}

#[test]
fn unit_an_edit_lands_on_the_graphemes_under_its_bullets() {
    let mut hidden = Hidden::default();
    assert_eq!(hidden.replace(&(0..0), "abcd"), bullets(4));
    assert_eq!(hidden.replace(&(bullets(1)..bullets(3)), "XYZ"), bullets(4));
    assert_eq!(hidden.text, "aXYZd");
    assert_eq!(hidden.replace(&(bullets(5)..bullets(5)), "!"), bullets(6));
    assert_eq!(hidden.replace(&(0..bullets(1)), ""), 0);
    assert_eq!(hidden.text, "XYZd!");
}

#[test]
fn unit_line_breaks_are_left_out() {
    let mut hidden = Hidden::default();
    hidden.replace(&(0..0), "one\r\ntwo\n");
    assert_eq!(hidden.text, "onetwo");
}

#[test]
fn unit_debug_never_shows_the_text() {
    let mut hidden = Hidden::default();
    hidden.replace(&(0..0), "hunter2");
    assert!(!format!("{hidden:?}").contains("hunter2"));
}
