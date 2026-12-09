// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 03:04:30.770895
//+ Revised: 	2026/11/29 03:04:30.847468
// -----------------------------------------------------------------------------

//! The inline diff keeps what stayed and orders removals before additions.

use super::{LineChange::*, line_diff};

#[test]
fn unit_a_changed_line_is_removed_then_added_between_kept_ones() {
    let diff = line_diff("a\nb\nc", "a\nB\nc");
    assert_eq!(
        diff,
        [(Kept, "a"), (Removed, "b"), (Added, "B"), (Kept, "c")]
    );
}

#[test]
fn unit_a_new_file_is_only_added_lines() {
    assert_eq!(line_diff("", "one\ntwo"), [(Added, "one"), (Added, "two")]);
}

#[test]
fn unit_a_deleted_text_is_only_removed_lines() {
    assert_eq!(line_diff("gone", ""), [(Removed, "gone")]);
}

#[test]
fn unit_identical_texts_are_all_kept() {
    assert_eq!(line_diff("x\ny", "x\ny"), [(Kept, "x"), (Kept, "y")]);
}

#[test]
fn unit_inserted_lines_keep_their_place() {
    let diff = line_diff("a\nd", "a\nb\nc\nd");
    assert_eq!(diff, [(Kept, "a"), (Added, "b"), (Added, "c"), (Kept, "d")]);
}

#[test]
fn unit_a_change_too_big_to_compare_is_shown_replaced() {
    let old = "o\n".repeat(600);
    let new = "n\n".repeat(500);
    let diff = line_diff(&old, &new);
    assert_eq!(diff.len(), 1_100);
    assert!(diff[..600].iter().all(|(change, _)| *change == Removed));
    assert!(diff[600..].iter().all(|(change, _)| *change == Added));
}

#[test]
fn regression_one_line_changed_in_a_long_file_is_still_one_line() {
    // The table covered the whole file, so a rewritten 2,000-line file past the cell limit showed
    // every line removed and added again.
    let old: String = (0..2_000).map(|line| format!("line {line}\n")).collect();
    let new = old.replace("line 1000\n", "line one thousand\n");
    let diff = line_diff(&old, &new);
    assert_eq!(diff.len(), 2_001);
    let changed: Vec<_> = diff.iter().filter(|(change, _)| *change != Kept).collect();
    assert_eq!(
        changed,
        [&(Removed, "line 1000"), &(Added, "line one thousand")]
    );
}

#[test]
fn unit_repeated_lines_at_both_ends_are_not_counted_twice() {
    assert_eq!(line_diff("a\na", "a"), [(Kept, "a"), (Removed, "a")]);
    assert_eq!(line_diff("a", "a\na"), [(Kept, "a"), (Added, "a")]);
}
