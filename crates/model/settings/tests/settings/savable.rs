// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:53:43.571682
//+ Revised: 	2026/11/24 07:48:00.988182
// -----------------------------------------------------------------------------

//! Ordinary use never stops the settings from being saved: what the file cannot hold is left out
//! and the rest is kept.

use super::*;
use orin_settings::{MAX_EXPANDED_FOLDERS, MAX_FIND_QUERY};

/// `settings` after a save and a load.
fn saved(settings: &WorkspaceSettings) -> WorkspaceSettings {
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    store.save(settings).unwrap();
    store.load().unwrap()
}

#[test]
fn regression_a_long_find_query_or_keyboard_search_does_not_stop_saving() {
    // Pasting a file into the find bar used to fail every later save.
    let mut settings = fixed_settings();
    settings.find.query = "é".repeat(MAX_FIND_QUERY + 500);
    settings.keyboard_search = "k".repeat(MAX_FIND_QUERY + 1);
    let restored = saved(&settings);
    assert_eq!(restored.find.query, "é".repeat(MAX_FIND_QUERY));
    assert_eq!(restored.keyboard_search.len(), MAX_FIND_QUERY);
    assert_eq!(restored.selected_file, settings.selected_file);
}

#[test]
fn regression_agent_options_past_the_limits_do_not_stop_saving() {
    let mut settings = fixed_settings();
    let options = settings.agent_options.entry("codex".into()).or_default();
    for index in 0..MAX_AGENT_OPTIONS + 5 {
        options.insert(format!("option{index:02}"), "value".into());
    }
    options.insert("a-long".into(), "x".repeat(MAX_AGENT_OPTION_TEXT + 1));
    options.insert("an-empty".into(), String::new());
    let restored = saved(&settings).agent_options;
    assert_eq!(restored["codex"].len(), MAX_AGENT_OPTIONS);
    assert!(restored["codex"].contains_key("option00"));
    assert!(!restored["codex"].contains_key("a-long"));
    assert_eq!(restored["claude"], settings.agent_options["claude"]);
}

/// A folder or file name the file system allows but Unicode text does not.
#[cfg(windows)]
fn not_unicode() -> PathBuf {
    use std::os::windows::ffi::OsStringExt;
    PathBuf::from(std::ffi::OsString::from_wide(&[0x66, 0xD800, 0x6F]))
}

#[cfg(unix)]
fn not_unicode() -> PathBuf {
    use std::os::unix::ffi::OsStringExt;
    PathBuf::from(std::ffi::OsString::from_vec(vec![b'f', 0xFF, b'o']))
}

#[test]
fn regression_a_path_that_is_not_unicode_does_not_stop_saving() {
    // JSON has no form for it, so writing the file failed until the folder was collapsed.
    let mut settings = fixed_settings();
    settings.expanded_folders.push(not_unicode());
    settings.selected_file = Some(not_unicode());
    let bad_project = std::env::temp_dir().join(not_unicode());
    settings.project = Some(bad_project.clone());
    settings.recent_projects = vec![bad_project.clone(), absolute("kept")];
    settings.tool_directories = vec![bad_project];
    let groups = &mut settings.layout.workbench.groups;
    groups.tabs = [
        vec![not_unicode(), PathBuf::from("kept.rs")],
        vec![not_unicode()],
    ];
    groups.second.selected_file = Some(not_unicode());
    let restored = saved(&settings);
    assert_eq!(restored.expanded_folders, fixed_settings().expanded_folders);
    assert_eq!(restored.recent_projects, [absolute("kept")]);
    assert!(restored.tool_directories.is_empty());
    let groups = &restored.layout.workbench.groups;
    assert_eq!(groups.tabs, [vec![PathBuf::from("kept.rs")], Vec::new()]);
    let files = [
        &restored.project,
        &restored.selected_file,
        &groups.second.selected_file,
    ];
    assert!(files.into_iter().all(Option::is_none));
}

#[test]
fn settings_the_file_can_hold_are_saved_unchanged() {
    let settings = fixed_settings();
    assert_eq!(settings.savable(), settings);
    assert_eq!(saved(&settings), settings);
}

#[test]
fn regression_a_remembered_path_past_the_length_limit_does_not_stop_saving() {
    // A project in a path longer than the file keeps used to fail every later save.
    let mut settings = fixed_settings();
    settings.recent_projects = vec![absolute(&"a".repeat(4_096)), absolute("kept")];
    let restored = saved(&settings);
    assert_eq!(restored.recent_projects, vec![absolute("kept")]);
    assert_eq!(restored.selected_file, settings.selected_file);
}

#[test]
fn regression_a_settings_file_from_before_the_path_limit_still_opens() {
    let mut value = serde_json::to_value(fixed_settings()).unwrap();
    value["recent_projects"] = serde_json::json!([absolute(&"a".repeat(4_096)), absolute("kept")]);
    let restored = WorkspaceSettings::from_json(value).unwrap();
    assert_eq!(restored.recent_projects, vec![absolute("kept")]);
}

#[test]
fn regression_expanded_folders_past_the_limit_close_the_oldest_and_are_saved_capped() {
    let mut settings = fixed_settings();
    settings.expanded_folders.clear();
    for index in 0..MAX_EXPANDED_FOLDERS + 3 {
        settings.expand_folder(PathBuf::from(format!("dir{index}")));
    }
    assert_eq!(settings.expanded_folders.len(), MAX_EXPANDED_FOLDERS);
    assert_eq!(settings.expanded_folders[0], PathBuf::from("dir3"));
    let restored = saved(&settings);
    assert_eq!(restored.expanded_folders, settings.expanded_folders);
}

#[test]
fn regression_expanded_folders_with_long_paths_cannot_fill_the_settings_file() {
    let mut settings = fixed_settings();
    for index in 0..MAX_EXPANDED_FOLDERS {
        settings.expand_folder(PathBuf::from(format!("{index:04}{}", "a".repeat(4_000))));
    }
    let restored = saved(&settings);
    assert!(restored.expanded_folders.len() > 50);
    let newest = restored.expanded_folders.last().unwrap();
    assert!(newest.to_str().unwrap().starts_with("0999"));
}

#[test]
fn regression_a_file_with_too_many_expanded_folders_opens_with_the_newest() {
    let mut value = serde_json::to_value(fixed_settings()).unwrap();
    let folders: Vec<String> = (0..MAX_EXPANDED_FOLDERS + 2)
        .map(|index| format!("dir{index}"))
        .collect();
    value["expanded_folders"] = serde_json::json!(folders);
    let restored = WorkspaceSettings::from_json(value).unwrap();
    assert_eq!(restored.expanded_folders.len(), MAX_EXPANDED_FOLDERS);
    assert_eq!(restored.expanded_folders[0], PathBuf::from("dir2"));
}
