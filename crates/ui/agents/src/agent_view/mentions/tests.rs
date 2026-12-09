// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 05:41:50.617184
//+ Revised: 	2026/11/30 05:41:50.617184
// -----------------------------------------------------------------------------

//! Which mention the caret is in, and the text a picked path becomes.

use super::*;

#[test]
fn unit_an_at_at_the_start_or_after_a_space_opens_a_mention() {
    assert_eq!(typed_mention("@", 1).map(|found| found.typed), Some(""));
    let draft = "look at @src/ap now";
    let found = typed_mention(draft, 15).unwrap();
    assert_eq!(found.typed, "src/ap");
    assert_eq!(&draft[found.range], "@src/ap");
    assert_eq!(typed_mention("line\n@ap", 8).unwrap().typed, "ap");
}

#[test]
fn unit_an_at_inside_a_word_or_after_a_space_is_none() {
    assert_eq!(typed_mention("me@host", 7), None);
    assert_eq!(
        typed_mention("@src/app.rs then", 16),
        None,
        "past the space"
    );
    assert_eq!(typed_mention("@\"my no", 7), None, "a quoted path");
    assert_eq!(typed_mention("@ñ", 2), None, "inside a character");
}

#[test]
fn unit_a_path_with_a_space_is_quoted() {
    assert_eq!(mention_text("src/app.rs"), "@src/app.rs ");
    assert_eq!(mention_text("docs/my notes.md"), "@\"docs/my notes.md\" ");
}

#[test]
fn unit_the_highlight_wraps_and_escape_holds_until_the_draft_changes() {
    let mut menu = MentionMenu::default();
    let rows = ["a.rs", "b.rs", "c.rs"];
    assert_eq!(menu.step(&rows, Move::Up), 2);
    assert_eq!(
        menu.highlighted_row(&["c.rs", "a.rs"]),
        0,
        "follows its path"
    );
    assert_eq!(menu.highlighted_row(&["a.rs"]), 0, "gone: the first row");
    menu.dismiss("@a");
    assert!(menu.dismissed("@a"));
    menu.draft_changed("@ab");
    assert!(!menu.dismissed("@a"));
}
