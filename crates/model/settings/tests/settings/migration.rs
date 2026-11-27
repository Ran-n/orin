// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:51.149852
//+ Revised: 	2026/11/24 07:48:00.864839
// -----------------------------------------------------------------------------

//! Older and partial settings files still load, with nothing lost.

use super::*;

#[test]
fn absent_fields_use_defaults_and_unknown_fields_are_ignored() {
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    fs::write(
        store.path(),
        r#"{"schema_version":1,"future_optional":"safe"}"#,
    )
    .unwrap();
    // A version 1 file without `terminal_visible` showed the terminal, so the drawer is open.
    let mut expected = WorkspaceSettings::default();
    expected.layout.terminal_open = true;
    assert_eq!(store.load().unwrap(), expected);
}

#[test]
fn migration_upgrades_the_v1_golden_file_without_losing_choices() {
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    let v1 = golden(include_str!("../golden/workspace-v1.json"));
    fs::write(store.path(), &v1).unwrap();
    let migrated = store.load().unwrap();
    assert_eq!(migrated.schema_version, 3);
    assert_eq!(migrated.viewer_mode, ViewerMode::Staged);
    assert_eq!(migrated.selected_file, Some(PathBuf::from("src/main.rs")));
    assert_eq!(migrated.editor_cursor, 17);
    assert_eq!(migrated.selected_provider, "gemini");
    assert_eq!(migrated.active_session, 2);
    assert_eq!((migrated.width, migrated.height), (1440.0, 900.0));
    assert_eq!(migrated.position, Some((50.0, -12.0)));
    assert!(!migrated.maximized, "older files say nothing of it");
    assert_eq!(
        migrated.expanded_folders,
        vec![PathBuf::from("src"), PathBuf::from("docs")]
    );
    // The hidden v1 terminal leaves the drawer closed; the review region stays shown.
    assert!(!migrated.layout.terminal_open);
    assert!(migrated.layout.supervisor.pane.review.visible);
    // Loading never rewrites the file; the first save writes schema 3.
    assert_eq!(golden(&fs::read_to_string(store.path()).unwrap()), v1);
    store.save(&migrated).unwrap();
    let saved: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(store.path()).unwrap()).unwrap();
    assert_eq!(saved["schema_version"], 3);
    assert!(saved.get("active_pane").is_none() && saved.get("terminal_visible").is_none());
    assert!(saved.get("columns").is_none());
    assert_eq!(store.load().unwrap(), migrated);
}

#[test]
fn migration_maps_every_v1_viewer_mode_and_terminal_state() {
    for (index, mode) in ViewerMode::ALL.into_iter().enumerate() {
        for visible in [true, false] {
            let json = serde_json::json!({
                "schema_version": 1,
                "viewer_mode": index,
                "terminal_visible": visible,
                "active_pane": "agents",
            });
            let settings = WorkspaceSettings::from_json(json).unwrap();
            assert_eq!(settings.viewer_mode, mode);
            assert_eq!(settings.layout.terminal_open, visible);
        }
    }
}

/// A version 2 file whose `collapsed` columns were hidden and every other column shown.
fn from_v2(collapsed: &[&str]) -> WorkspaceSettings {
    let column = |name| serde_json::json!({"width": 999.0, "collapsed": collapsed.contains(&name)});
    let json = serde_json::json!({
        "schema_version": 2,
        "columns": {
            "order": ["terminal", "files", "code", "agents"],
            "files": column("files"),
            "code": column("code"),
            "agents": column("agents"),
            "terminal": column("terminal"),
        },
    });
    WorkspaceSettings::from_json(json).unwrap()
}

#[test]
fn migration_v2_hides_the_review_only_when_files_and_code_were_both_hidden() {
    let cases: [(&[&str], bool); 4] = [
        (&["files", "code"], false),
        (&["files"], true),
        (&["code"], true),
        (&[], true),
    ];
    for (collapsed, review) in cases {
        let settings = from_v2(collapsed);
        assert_eq!(
            settings.layout.supervisor.pane.review.visible, review,
            "{collapsed:?}"
        );
    }
}

#[test]
fn migration_v2_opens_the_drawer_for_a_shown_terminal_and_resets_widths() {
    assert!(from_v2(&[]).layout.terminal_open);
    assert!(!from_v2(&["terminal"]).layout.terminal_open);
    let settings = from_v2(&[]);
    let defaults = WorkspaceSettings::default().layout;
    assert_eq!(settings.layout.supervisor.order, defaults.supervisor.order);
    assert_eq!(
        settings.layout.supervisor.agents,
        defaults.supervisor.agents
    );
    assert_eq!(settings.layout.terminal_height, defaults.terminal_height);
    assert_eq!(settings.schema_version, 3);
}

#[test]
fn migration_v2_golden_file_keeps_every_other_choice() {
    let v2 = golden(include_str!("../golden/workspace-v2.json"));
    let settings = WorkspaceSettings::from_json(serde_json::from_str(&v2).unwrap()).unwrap();
    let fixed = fixed_settings();
    assert_eq!(settings.selected_file, fixed.selected_file);
    assert_eq!(settings.appearance, fixed.appearance);
    assert_eq!(settings.updates, fixed.updates);
    assert_eq!(settings.page, fixed.page);
    // Its Terminal column was collapsed, so the drawer starts closed.
    assert!(!settings.layout.terminal_open);
}

#[test]
fn early_v2_files_without_order_or_appearance_keep_the_defaults() {
    let json = serde_json::json!({
        "schema_version": 2,
        "columns": {"files": {"width": 250.0, "collapsed": false}},
    });
    let settings = WorkspaceSettings::from_json(json).unwrap();
    assert_eq!(settings.layout.supervisor.order, SupervisorLayout::REGIONS);
    assert_eq!(settings.appearance, Appearance::default());
}
