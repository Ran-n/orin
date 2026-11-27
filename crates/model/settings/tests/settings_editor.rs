// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 17:45:40.453137
//+ Revised: 	2026/11/24 07:48:01.226611
// -----------------------------------------------------------------------------

//! What the settings remember about the editor: the viewer mode, the cursor and the find query.

use orin_project::MAX_FILE_BYTES;
use orin_settings::{MAX_FIND_QUERY, SettingsError, SettingsStore, ViewerMode, WorkspaceSettings};
use std::fs;
use tempfile::TempDir;

#[test]
fn existing_schema_one_documents_default_editor_state_to_zero() {
    let settings = WorkspaceSettings::from_json(serde_json::json!({"schema_version": 1})).unwrap();
    assert_eq!(settings.viewer_mode, ViewerMode::File);
    assert_eq!(settings.editor_cursor, 0);
    settings.validate().unwrap();
}

#[test]
fn all_three_viewer_modes_and_cursor_boundaries_validate() {
    for viewer_mode in ViewerMode::ALL {
        for editor_cursor in [0, MAX_FILE_BYTES] {
            let settings = WorkspaceSettings {
                viewer_mode,
                editor_cursor,
                ..WorkspaceSettings::default()
            };
            settings.validate().unwrap();
        }
    }
    for damaged in ["3", "null"] {
        let json = format!(r#"{{"schema_version":2,"viewer_mode":{damaged}}}"#);
        assert!(matches!(
            WorkspaceSettings::from_json(serde_json::from_str(&json).unwrap()),
            Err(SettingsError::Json(_))
        ));
    }
    let settings = WorkspaceSettings {
        editor_cursor: MAX_FILE_BYTES + 1,
        ..WorkspaceSettings::default()
    };
    assert!(matches!(
        settings.validate(),
        Err(SettingsError::Invalid("editor cursor"))
    ));
}

#[test]
fn invalid_editor_state_cannot_replace_existing_settings() {
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    store.save(&WorkspaceSettings::default()).unwrap();
    let original = fs::read(store.path()).unwrap();
    let mut narrow = WorkspaceSettings::default();
    narrow.layout.supervisor.pane.review.width = 1.0;
    let beyond_file = WorkspaceSettings {
        editor_cursor: MAX_FILE_BYTES + 1,
        ..WorkspaceSettings::default()
    };
    for invalid in [beyond_file, narrow] {
        assert!(store.save(&invalid).is_err());
        assert_eq!(fs::read(store.path()).unwrap(), original);
    }
}

#[test]
fn regression_a_viewer_mode_from_a_newer_orin_shows_the_file() {
    // An unknown name used to keep the whole settings file from opening.
    let json = serde_json::json!({"schema_version": 3, "viewer_mode": "blame"});
    let settings = WorkspaceSettings::from_json(json).unwrap();
    assert_eq!(settings.viewer_mode, ViewerMode::File);
}

#[test]
fn find_query_up_to_the_limit_validates_and_a_longer_one_is_refused() {
    let mut settings = WorkspaceSettings::default();
    settings.find.query = "é".repeat(MAX_FIND_QUERY);
    assert!(settings.validate().is_ok());
    settings.find.query.push('x');
    assert!(matches!(
        settings.validate(),
        Err(SettingsError::Invalid("find query"))
    ));
}

#[test]
fn a_file_without_find_loads_with_an_empty_query() {
    let mut value = serde_json::to_value(WorkspaceSettings::default()).unwrap();
    value.as_object_mut().unwrap().remove("find");
    let settings = WorkspaceSettings::from_json(value).unwrap();
    assert_eq!(settings.find, Default::default());
}
