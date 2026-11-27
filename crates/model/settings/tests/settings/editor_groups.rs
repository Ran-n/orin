// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 16:03:26.549720
//+ Revised: 	2026/11/18 13:03:59.714809
// -----------------------------------------------------------------------------

//! Workbench's editor groups: a split moves the open tab into the second group, closing a tab
//! opens its neighbour, and a group left without tabs closes.

use super::*;
use orin_settings::SplitDirection;

fn path(name: &str) -> PathBuf {
    PathBuf::from(name)
}

/// One group with `tabs` open, the last of them shown.
fn with_tabs(tabs: &[&str]) -> WorkspaceSettings {
    let mut settings = WorkspaceSettings::default();
    settings.layout.workbench.groups.tabs[0] = tabs.iter().map(|tab| path(tab)).collect();
    settings.selected_file = tabs.last().map(|tab| path(tab));
    settings
}

#[test]
fn a_split_moves_the_open_tab_into_the_second_group() {
    let mut settings = with_tabs(&["a.rs", "b.rs"]);
    settings.viewer_mode = ViewerMode::Unstaged;
    assert!(settings.split_editor(SplitDirection::Down));
    let groups = &settings.layout.workbench.groups;
    assert_eq!(groups.split, Some(SplitDirection::Down));
    assert_eq!(groups.tabs, [vec![path("a.rs")], vec![path("b.rs")]]);
    assert_eq!(groups.active_group(), 1, "the new group has the focus");
    assert_eq!(settings.document_file(1), Some(&path("b.rs")));
    assert_eq!(
        settings.document_mode(1),
        ViewerMode::Unstaged,
        "the view moves with it"
    );
    assert_eq!(
        settings.selected_file,
        Some(path("a.rs")),
        "the first group shows its neighbour"
    );
    assert!(
        !settings.split_editor(SplitDirection::Right),
        "at most two groups"
    );
}

#[test]
fn nothing_to_split_without_an_open_file() {
    let mut settings = WorkspaceSettings::default();
    assert!(!settings.split_editor(SplitDirection::Right));
    assert_eq!(settings.layout.workbench.groups.split, None);
}

#[test]
fn closing_the_open_tab_opens_its_neighbour() {
    let mut settings = with_tabs(&["a.rs", "b.rs", "c.rs"]);
    settings.selected_file = Some(path("b.rs"));
    assert!(settings.close_editor_tab(0, &path("b.rs")));
    assert_eq!(
        settings.selected_file,
        Some(path("c.rs")),
        "the one after it"
    );
    assert!(settings.close_editor_tab(0, &path("c.rs")));
    assert_eq!(
        settings.selected_file,
        Some(path("a.rs")),
        "then the one before it"
    );
    assert!(settings.close_editor_tab(0, &path("a.rs")));
    assert_eq!(settings.selected_file, None);
    assert!(
        !settings.close_editor_tab(0, &path("a.rs")),
        "already closed"
    );
}

#[test]
fn closing_another_tab_keeps_the_open_one() {
    let mut settings = with_tabs(&["a.rs", "b.rs"]);
    settings.editor_cursor = 42;
    assert!(settings.close_editor_tab(0, &path("a.rs")));
    assert_eq!(settings.selected_file, Some(path("b.rs")));
    assert_eq!(settings.editor_cursor, 42);
}

#[test]
fn another_folder_starts_with_no_files_open() {
    let mut settings = with_tabs(&["a.rs", "b.rs"]);
    settings.split_editor(SplitDirection::Right);
    settings.viewer_mode = ViewerMode::Staged;
    settings.forget_open_files();
    assert_eq!(settings.selected_file, None);
    assert_eq!(settings.viewer_mode, ViewerMode::File);
    assert_eq!(
        settings.layout.workbench.groups,
        orin_settings::EditorGroups::default()
    );
}

#[test]
fn an_empty_group_closes() {
    let mut settings = with_tabs(&["a.rs", "b.rs"]);
    settings.split_editor(SplitDirection::Right);
    assert!(settings.close_editor_tab(1, &path("b.rs")));
    let groups = &settings.layout.workbench.groups;
    assert_eq!(
        (groups.split, groups.active_group()),
        (None, 0),
        "the second group went"
    );
    assert_eq!(settings.selected_file, Some(path("a.rs")));
    // Emptying the first group instead: it takes the second group's tabs and file.
    let mut settings = with_tabs(&["a.rs", "b.rs"]);
    settings.split_editor(SplitDirection::Down);
    assert!(settings.close_editor_tab(0, &path("a.rs")));
    let groups = &settings.layout.workbench.groups;
    assert_eq!(groups.split, None);
    assert_eq!(groups.tabs, [vec![path("b.rs")], vec![]]);
    assert_eq!(settings.selected_file, Some(path("b.rs")));
    assert_eq!(settings.document_file(1), None);
}
