// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:50.904732
//+ Revised: 	2026/11/24 07:47:46.670072
// -----------------------------------------------------------------------------

//! Closing, stepping over and deleting paired characters.

use super::{parse, shown};
use crate::{auto_close, delete_pair, step_over};

fn typed(marked: &str, character: char) -> Option<String> {
    let (text, selection) = parse(marked);
    auto_close(&text, &selection, character).map(|edit| shown(&text, &edit))
}

#[test]
fn unit_openers_insert_their_closer() {
    assert_eq!(typed("f|", '(').as_deref(), Some("f(|)"));
    assert_eq!(typed("|", '{').as_deref(), Some("{|}"));
    assert_eq!(typed("x = |", '"').as_deref(), Some("x = \"|\""));
    assert_eq!(typed("|", 'a'), None, "not an opener");
}

#[test]
fn unit_no_pair_before_a_word_or_a_quote_after_a_letter() {
    assert_eq!(typed("|name", '('), None);
    assert_eq!(typed("don|", '\''), None);
    assert_eq!(typed("año|", '"'), None, "Unicode letters count");
}

#[test]
fn unit_a_selection_is_wrapped() {
    assert_eq!(typed("[word]", '(').as_deref(), Some("([word])"));
    assert_eq!(typed("[word]", '`').as_deref(), Some("`[word]`"));
}

#[test]
fn unit_typing_the_closer_steps_over_it() {
    assert_eq!(step_over("f()", 2, ')'), Some(3));
    assert_eq!(step_over("f(", 2, ')'), None);
    assert_eq!(step_over("f()", 2, 'x'), None);
}

#[test]
fn unit_backspace_in_an_empty_pair_deletes_both() {
    let (text, selection) = parse("f(|)");
    let edit = delete_pair(&text, selection.start).expect("a pair");
    assert_eq!(shown(&text, &edit), "f|");
    assert!(delete_pair("f(x)", 3).is_none());
    assert!(delete_pair("", 0).is_none());
}

#[test]
fn unit_only_a_closer_is_stepped_over() {
    assert_eq!(step_over("a", 0, 'a'), None);
    assert_eq!(step_over("(", 0, '('), None);
}
