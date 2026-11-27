// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:50.215470
//+ Revised: 	2026/11/24 07:47:44.717307
// -----------------------------------------------------------------------------

//! Finding the bracket that matches the one at the caret.

use crate::matching_bracket;

#[test]
fn unit_the_bracket_after_the_caret_wins_then_the_one_before() {
    let text = "f(a[1]) {}";
    assert_eq!(matching_bracket(text, 1), Some((1, 6)));
    assert_eq!(matching_bracket(text, 7), Some((6, 1)), "just after `)`");
    assert_eq!(matching_bracket(text, 3), Some((3, 5)));
    assert_eq!(matching_bracket(text, 9), Some((9, 8)));
}

#[test]
fn unit_nesting_counts_and_unbalanced_finds_nothing() {
    assert_eq!(matching_bracket("((()))", 0), Some((0, 5)));
    assert_eq!(matching_bracket("(()", 0), None);
    assert_eq!(matching_bracket("abc", 1), None);
    assert_eq!(matching_bracket("", 0), None);
    assert_eq!(
        matching_bracket("é(x)", 2),
        Some((2, 4)),
        "offsets are bytes"
    );
}
