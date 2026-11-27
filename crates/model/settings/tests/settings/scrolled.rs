// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:45.221081
//+ Revised: 	2026/11/24 11:25:45.221081
// -----------------------------------------------------------------------------

//! Where files and the tree were scrolled: kept for the newest files, within the file's limits, and
//! forgotten with the folder.

use super::*;
use orin_settings::MAX_SCROLLED_FILES;
use std::path::Path;

fn at(path: &str, line: usize) -> ScrolledFile {
    ScrolledFile {
        path: PathBuf::from(path),
        line,
    }
}

/// What a save and a load make of `settings`.
fn restored(settings: &WorkspaceSettings) -> WorkspaceSettings {
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    store.save(settings).unwrap();
    store.load().unwrap()
}

fn scrolled(files: Vec<ScrolledFile>) -> WorkspaceSettings {
    WorkspaceSettings {
        scroll_lines: files,
        ..WorkspaceSettings::default()
    }
}

#[test]
fn unit_scroll_positions_are_the_same_after_a_restart() {
    let mut settings = scrolled(vec![at("src/a.rs", 120), at("b.md", 0)]);
    settings.tree_row = 42;
    let loaded = restored(&settings);
    assert_eq!(loaded.scroll_line(Path::new("src/a.rs")), Some(120));
    assert_eq!(loaded.scroll_line(Path::new("b.md")), Some(0));
    assert_eq!(loaded.scroll_line(Path::new("c.rs")), None);
    assert_eq!(loaded.tree_row, 42);
}

#[test]
fn contract_a_file_from_before_positions_or_with_unknown_fields_loads() {
    let old = WorkspaceSettings::from_json(serde_json::json!({"schema_version": 3})).unwrap();
    assert!(old.scroll_lines.is_empty());
    assert_eq!(old.tree_row, 0);
    let newer = serde_json::json!({
        "schema_version": 3,
        "scroll_lines": [{"path": "a.rs", "line": 7, "column": 3}, {"path": "b.rs"}],
    });
    let newer = WorkspaceSettings::from_json(newer).unwrap();
    assert_eq!(newer.scroll_lines, [at("a.rs", 7), at("b.rs", 0)]);
}

#[test]
fn unit_a_file_scrolled_again_is_the_newest_and_kept_once() {
    let mut settings = scrolled(vec![at("a.rs", 1), at("b.rs", 2)]);
    settings.remember_scroll(Path::new("a.rs"), 9);
    assert_eq!(settings.scroll_lines, [at("b.rs", 2), at("a.rs", 9)]);
}

#[test]
fn unit_past_the_limit_the_oldest_file_is_forgotten() {
    let mut settings = WorkspaceSettings::default();
    for index in 0..MAX_SCROLLED_FILES + 3 {
        settings.remember_scroll(Path::new(&format!("{index}.rs")), index);
    }
    assert_eq!(settings.scroll_lines.len(), MAX_SCROLLED_FILES);
    assert_eq!(settings.scroll_lines[0], at("3.rs", 3));
    assert_eq!(restored(&settings).scroll_lines, settings.scroll_lines);
}

#[test]
fn unit_a_file_with_too_many_positions_opens_with_the_newest() {
    let files: Vec<_> = (0..MAX_SCROLLED_FILES + 2)
        .map(|index| serde_json::json!({"path": format!("{index}.rs"), "line": index}))
        .collect();
    let value = serde_json::json!({"schema_version": 3, "scroll_lines": files});
    let loaded = WorkspaceSettings::from_json(value).unwrap();
    assert_eq!(loaded.scroll_lines.len(), MAX_SCROLLED_FILES);
    assert_eq!(loaded.scroll_lines[0], at("2.rs", 2));
}

#[test]
fn unit_a_path_the_file_cannot_hold_is_left_out() {
    let long = "a".repeat(4_097);
    let loaded = restored(&scrolled(vec![at(&long, 1), at("kept.rs", 2)]));
    assert_eq!(loaded.scroll_lines, [at("kept.rs", 2)]);
}

#[test]
fn unit_long_paths_cannot_fill_the_settings_file() {
    let mut settings = WorkspaceSettings::default();
    for index in 0..MAX_SCROLLED_FILES {
        let path = format!("{index:03}{}", "a".repeat(4_000));
        settings.remember_scroll(Path::new(&path), index);
    }
    let loaded = restored(&settings);
    assert!((20..MAX_SCROLLED_FILES).contains(&loaded.scroll_lines.len()));
    let newest = loaded.scroll_lines.last().unwrap();
    assert!(newest.path.to_str().unwrap().starts_with("199"));
}

#[test]
fn unit_a_position_outside_the_folder_is_refused() {
    for path in ["../up.rs", "/root.rs"] {
        let value = serde_json::json!({
            "schema_version": 3,
            "scroll_lines": [{"path": path, "line": 1}],
        });
        assert!(
            matches!(
                WorkspaceSettings::from_json(value),
                Err(SettingsError::Invalid(_))
            ),
            "{path}"
        );
    }
}

#[test]
fn unit_another_folder_starts_without_the_last_ones_places() {
    let mut settings = scrolled(vec![at("a.rs", 1)]);
    settings.tree_row = 3;
    settings.selected_file = Some(PathBuf::from("a.rs"));
    settings.expand_folder(PathBuf::from("src"));
    settings.forget_folder();
    assert!(settings.scroll_lines.is_empty() && settings.expanded_folders.is_empty());
    assert_eq!((settings.tree_row, settings.selected_file), (0, None));
}
