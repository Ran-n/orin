// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:51.215629
//+ Revised: 	2026/11/24 04:30:10.968896
// -----------------------------------------------------------------------------

//! The settings file on disk: loading, saving, and never losing what was there.

use super::*;

#[test]
fn missing_file_uses_defaults_without_creating_files() {
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("missing/workspace.json"));
    assert_eq!(store.load().unwrap(), WorkspaceSettings::default());
    assert!(!store.path().exists());
    assert!(
        SettingsStore::default_path()
            .unwrap()
            .ends_with("workspace.json")
    );
}

#[test]
fn saves_exact_golden_schema_and_restores_into_fresh_store() {
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("nested/workspace.json"));
    let settings = fixed_settings();
    store.save(&settings).unwrap();
    let actual = fs::read_to_string(store.path())
        .unwrap()
        .replace("\r\n", "\n");
    let golden = golden(include_str!("../golden/workspace-v3.json"));
    assert_eq!(actual, golden);
    let parsed: WorkspaceSettings = serde_json::from_str(&golden).unwrap();
    assert_eq!(parsed, settings);
    let restored = SettingsStore::new(directory.path().join("fresh/workspace.json"));
    restored.save(&parsed).unwrap();
    assert_eq!(restored.load().unwrap(), settings);
}

#[test]
fn regression_a_file_from_before_maximized_still_loads() {
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    let golden = golden(include_str!("../golden/workspace-v3.json"));
    let older = golden.replace("  \"maximized\": true,\n", "");
    assert_ne!(older, golden);
    fs::write(store.path(), older).unwrap();
    let expected = WorkspaceSettings {
        maximized: false,
        ..fixed_settings()
    };
    assert_eq!(store.load().unwrap(), expected);
}

#[test]
fn incompatible_or_corrupt_settings_are_preserved_on_load_and_save() {
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    for contents in [
        r#"{"schema_version":4}"#,
        r#"{"schema_version":0}"#,
        r#"{"schema_version":1,"viewer_mode":7}"#,
        r#"{"schema_version":1,"terminal_visible":"no"}"#,
        r#"{"schema_version":2,"columns":{"files":{"collapsed":"no"}}}"#,
        "not json",
    ] {
        fs::write(store.path(), contents).unwrap();
        assert!(store.load().is_err());
        assert!(store.save(&WorkspaceSettings::default()).is_err());
        assert_eq!(fs::read_to_string(store.path()).unwrap(), contents);
    }
    fs::write(store.path(), r#"{"schema_version":99}"#).unwrap();
    assert!(matches!(
        store.load(),
        Err(SettingsError::UnsupportedSchema(99))
    ));
}

#[test]
fn no_op_save_preserves_existing_formatting_and_leaves_no_temporary_files() {
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    // A current-schema file that already holds these settings is left byte-for-byte as it is.
    fs::write(store.path(), "{\"schema_version\":3}\n").unwrap();
    store.save(&WorkspaceSettings::default()).unwrap();
    assert_eq!(
        fs::read_to_string(store.path()).unwrap(),
        "{\"schema_version\":3}\n"
    );
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
    store.save(&fixed_settings()).unwrap();
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
}

#[test]
fn invalid_new_settings_leave_existing_file_untouched() {
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    store.save(&fixed_settings()).unwrap();
    let original = fs::read(store.path()).unwrap();
    let invalid = WorkspaceSettings {
        width: f32::NAN,
        ..fixed_settings()
    };
    assert!(matches!(
        store.save(&invalid),
        Err(SettingsError::Invalid(_))
    ));
    assert_eq!(fs::read(store.path()).unwrap(), original);
}

#[test]
fn atomic_replacement_never_exposes_partial_json_to_readers() {
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    store.save(&WorkspaceSettings::default()).unwrap();
    let reader = store.clone();
    let handle = std::thread::spawn(move || {
        for _ in 0..100 {
            reader.load().unwrap();
        }
    });
    for active_session in 0..25 {
        store
            .save(&WorkspaceSettings {
                active_session,
                ..WorkspaceSettings::default()
            })
            .unwrap();
    }
    handle.join().unwrap();
    assert_eq!(store.load().unwrap().active_session, 24);
}

#[cfg(windows)]
#[test]
fn failed_atomic_replace_preserves_original_and_cleans_temporary_file() {
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    store.save(&WorkspaceSettings::default()).unwrap();
    let original = fs::read(store.path()).unwrap();
    let original_permissions = fs::metadata(store.path()).unwrap().permissions();
    let mut permissions = original_permissions.clone();
    permissions.set_readonly(true);
    fs::set_permissions(store.path(), permissions.clone()).unwrap();
    assert!(store.save(&fixed_settings()).is_err());
    assert_eq!(fs::read(store.path()).unwrap(), original);
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
    fs::set_permissions(store.path(), original_permissions).unwrap();
}
