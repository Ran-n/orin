/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:51.280619
+ Revised: 	2026/12/02 16:35:26.224921
*/

//! Settings that Orin could not have written are refused.

use super::*;

#[test]
fn tool_folders_round_trip_and_reject_relative_paths() {
    let directory = tempfile::tempdir().unwrap();
    let store = SettingsStore::new(directory.path().join("settings.json"));
    let mut settings = WorkspaceSettings {
        tool_directories: vec![directory.path().join("tools")],
        ..WorkspaceSettings::default()
    };
    store.save(&settings).unwrap();
    assert_eq!(
        store.load().unwrap().tool_directories,
        settings.tool_directories
    );
    settings.tool_directories = vec![PathBuf::from("relative/tools")];
    assert!(settings.validate().is_err());
}

#[test]
fn invalid_skipped_versions_are_rejected() {
    for version in ["latest", "", "1.2", &"9".repeat(80)] {
        let mut settings = WorkspaceSettings::default();
        settings.updates.skipped_version = Some(version.to_owned());
        assert!(
            matches!(settings.validate(), Err(SettingsError::Invalid(_))),
            "{version:?}"
        );
    }
}

#[test]
fn regression_an_empty_selected_file_is_rejected() {
    // "" and "." name the project folder, which the editor can't open as a file.
    for path in ["", "."] {
        let settings = WorkspaceSettings {
            selected_file: Some(PathBuf::from(path)),
            ..WorkspaceSettings::default()
        };
        assert!(
            matches!(settings.validate(), Err(SettingsError::Invalid(_))),
            "{path:?}"
        );
    }
}

#[test]
fn invalid_paths_providers_window_dimensions_and_schema_are_rejected() {
    let mut settings = WorkspaceSettings {
        selected_file: Some(PathBuf::from("../secret")),
        ..WorkspaceSettings::default()
    };
    assert!(settings.validate().is_err());
    settings.selected_file = None;
    settings.expanded_folders = vec![PathBuf::from("src/../../outside")];
    assert!(settings.validate().is_err());
    settings.expanded_folders.clear();
    settings.selected_provider = "unknown".into();
    assert!(settings.validate().is_err());
    settings.selected_provider = "claude".into();
    settings.position = Some((f32::INFINITY, 0.0));
    assert!(settings.validate().is_err());
    settings.position = None;
    for scale in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        settings.position_scale = Some(scale);
        assert!(settings.validate().is_err(), "{scale}");
    }
    settings.position_scale = None;
    settings.height = -1.0;
    assert!(settings.validate().is_err());
    settings.height = 800.0;
    settings.schema_version = 9;
    assert!(settings.validate().is_err());
}

#[path = "validation/regions.rs"]
mod regions;
#[path = "validation/text_and_agents.rs"]
mod text_and_agents;

#[test]
fn the_chat_windows_place_round_trips_and_a_damaged_one_is_refused() {
    let directory = tempfile::tempdir().unwrap();
    let store = SettingsStore::new(directory.path().join("settings.json"));
    let place = WindowPlace {
        width: 760.0,
        height: 820.0,
        position: Some((40.0, 30.0)),
        position_scale: Some(1.5),
        maximized: false,
    };
    let mut settings = WorkspaceSettings {
        chat_window: Some(place),
        ..WorkspaceSettings::default()
    };
    store.save(&settings).unwrap();
    assert_eq!(store.load().unwrap().chat_window, Some(place));
    settings.chat_window = Some(WindowPlace {
        width: f32::NAN,
        ..place
    });
    assert!(settings.validate().is_err());
    let unopened = WorkspaceSettings::default();
    let file = serde_json::to_value(&unopened).unwrap();
    assert!(
        file.get("chat_window").is_none(),
        "left out of the file until a chat window opens"
    );
    assert_eq!(WindowPlace::default().width, 720.0);
    assert_eq!(WindowPlace::default().height, 800.0);
}
