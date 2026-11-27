// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:50.554274
//+ Revised: 	2026/11/27 03:02:36.009091
// -----------------------------------------------------------------------------

//! Finding and replacing text, with and without case.

use super::shown;
use crate::{
    Case::{Insensitive, Sensitive},
    matches, replace_all,
};

#[test]
fn unit_matches_with_and_without_case() {
    let text = "fn a() {}\nFn b() {}";
    assert_eq!(matches(text, "fn", Sensitive), vec![0..2]);
    assert_eq!(matches(text, "fn", Insensitive), vec![0..2, 10..12]);
    assert!(matches(text, "", Insensitive).is_empty());
    assert_eq!(
        matches("aaa", "aa", Sensitive),
        vec![0..2],
        "matches don't overlap"
    );
}

#[test]
fn unit_case_free_matching_is_unicode_aware() {
    assert_eq!(
        matches("Über über", "ÜBER", Insensitive),
        vec![0.."Über".len(), "Über ".len().."Über über".len()]
    );
}

#[test]
fn unit_replace_all_is_one_change() {
    let text = "a-b-c";
    let edit = replace_all(text, &matches(text, "-", Sensitive), "+").expect("matches");
    assert_eq!(shown(text, &edit), "a+b+|c");
    assert!(replace_all(text, &[], "+").is_none());
}

#[test]
fn regression_replace_all_refuses_matches_found_in_another_text() {
    // A match left over from a longer text ended the app.
    assert!(replace_all("short", std::slice::from_ref(&(2..9)), "x").is_none());
    assert!(replace_all("short", &[0..1, 7..8], "x").is_none());
    assert!(
        replace_all("é", std::slice::from_ref(&(1..2)), "x").is_none(),
        "inside a character"
    );
    assert!(
        replace_all("a-b-c", &[3..4, 1..2], "x").is_none(),
        "out of order"
    );
}
