// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 05:41:50.323237
//+ Revised: 	2026/11/30 05:41:50.323237
// -----------------------------------------------------------------------------

//! Which commands a draft names and how the menu keeps its choices.

use super::*;

fn commands(names: &[&str]) -> Vec<AvailableCommand> {
    names
        .iter()
        .map(|name| AvailableCommand {
            name: (*name).into(),
            description: String::new(),
            hint: None,
        })
        .collect()
}

#[test]
fn unit_a_slash_alone_matches_every_command() {
    let offered = commands(&["review", "plan", "web"]);
    assert_eq!(typed_command("/"), Some(""));
    assert_eq!(matching(&offered, ""), [0, 1, 2]);
}

#[test]
fn unit_names_starting_with_the_text_come_before_names_containing_it() {
    let offered = commands(&["prefer-review", "plan", "review"]);
    assert_eq!(matching(&offered, "re"), [2, 0]);
}

#[test]
fn unit_a_space_ends_the_command() {
    assert_eq!(typed_command("/review"), Some("review"));
    assert_eq!(typed_command("/mcp:tool_x-1"), Some("mcp:tool_x-1"));
    assert_eq!(typed_command("/review "), None);
    assert_eq!(typed_command("/review\n"), None);
}

#[test]
fn unit_text_not_starting_with_a_slash_is_no_command() {
    assert_eq!(typed_command("review"), None);
    assert_eq!(typed_command(" /review"), None);
    assert_eq!(typed_command("see /review"), None);
    assert_eq!(typed_command(""), None);
}

#[test]
fn unit_case_is_ignored() {
    let offered = commands(&["Review", "web"]);
    assert_eq!(matching(&offered, "REV"), [0]);
    assert!(matching(&offered, "xyz").is_empty());
}

#[test]
fn unit_escape_holds_until_the_draft_changes() {
    let offered = commands(&["review"]);
    let mut menu = CommandMenu::default();
    assert!(menu.rows(&offered, "/re").is_some());
    menu.dismiss("/re");
    assert!(menu.rows(&offered, "/re").is_none());
    menu.draft_changed("/rev");
    menu.draft_changed("/re");
    assert!(menu.rows(&offered, "/re").is_some(), "typing reopened it");
    assert!(menu.rows(&[], "/re").is_none(), "no commands, no menu");
}

#[test]
fn unit_the_highlight_wraps_and_follows_its_name() {
    let mut offered = commands(&["review", "plan", "web"]);
    let mut menu = CommandMenu::default();
    let rows = [0, 1, 2];
    assert_eq!(
        menu.step(&offered, &rows, Move::Up),
        2,
        "up from the top wraps"
    );
    assert_eq!(
        menu.step(&offered, &rows, Move::Down),
        0,
        "down from the end wraps"
    );
    menu.step(&offered, &rows, Move::Down);
    offered.remove(0);
    assert_eq!(menu.highlighted_row(&offered, &[0, 1]), 0, "plan moved up");
    offered.remove(0);
    assert_eq!(
        menu.highlighted_row(&offered, &[0]),
        0,
        "gone: the first row"
    );
}
