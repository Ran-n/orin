// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 01:04:22.636696
//+ Revised: 	2026/11/18 13:04:00.035270
// -----------------------------------------------------------------------------

//! Remembered keyboard shortcuts: older files load with none, changes round-trip, and a
//! damaged keymap is refused like any other damaged setting.

use super::*;
use orin_settings::{MAX_FIND_QUERY, MAX_KEY_TEXT, MAX_KEYMAP_OVERRIDES, MAX_KEYS_PER_ACTION};

fn defaults() -> Vec<String> {
    vec!["ctrl-shift-a".into(), "cmd-shift-a".into()]
}

#[test]
fn a_file_without_a_keymap_loads_with_the_defaults() {
    let settings = WorkspaceSettings::from_json(serde_json::json!({"schema_version": 3})).unwrap();
    assert_eq!(settings.keymap, Keymap::default());
    assert_eq!(
        settings.keymap.keys_for("show_all_agents", &defaults()),
        defaults()
    );
}

#[test]
fn an_empty_key_list_means_no_key_and_survives_a_save() {
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    let mut settings = WorkspaceSettings::default();
    settings
        .keymap
        .set("show_all_agents", Vec::new(), &defaults());
    store.save(&settings).unwrap();
    let loaded = store.load().unwrap();
    assert!(
        loaded
            .keymap
            .keys_for("show_all_agents", &defaults())
            .is_empty()
    );
}

#[test]
fn setting_the_defaults_back_forgets_the_change() {
    let mut keymap = Keymap::default();
    keymap.set("show_all_agents", vec!["ctrl-alt-a".into()], &defaults());
    assert_eq!(
        keymap.keys_for("show_all_agents", &defaults()),
        ["ctrl-alt-a"]
    );
    keymap.set("show_all_agents", defaults(), &defaults());
    assert!(keymap.overrides.is_empty());
}

#[test]
fn a_keymap_past_its_limits_is_refused() {
    let long = "k".repeat(MAX_KEY_TEXT + 1);
    let too_many_keys = vec!["ctrl-a".to_owned(); MAX_KEYS_PER_ACTION + 1];
    let mut overrides = Vec::new();
    overrides.push(serde_json::json!({ long.clone(): ["ctrl-a"] }));
    overrides.push(serde_json::json!({ "quit": [long] }));
    overrides.push(serde_json::json!({ "quit": too_many_keys }));
    overrides.push(serde_json::json!({ "quit": [""] }));
    let crowded: serde_json::Map<_, _> = (0..=MAX_KEYMAP_OVERRIDES)
        .map(|index| (format!("action_{index}"), serde_json::json!([])))
        .collect();
    overrides.push(serde_json::Value::Object(crowded));
    for keymap in overrides {
        let value = serde_json::json!({"schema_version": 3, "keymap": {"overrides": keymap}});
        assert!(
            matches!(
                WorkspaceSettings::from_json(value),
                Err(SettingsError::Invalid(_))
            ),
            "{keymap} should be refused"
        );
    }
}

#[test]
fn the_keyboard_search_is_kept_and_a_runaway_one_refused() {
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    let settings = WorkspaceSettings {
        keyboard_search: "agent".into(),
        ..WorkspaceSettings::default()
    };
    store.save(&settings).unwrap();
    assert_eq!(store.load().unwrap().keyboard_search, "agent");
    let long = "k".repeat(MAX_FIND_QUERY + 1);
    let value = serde_json::json!({"schema_version": 3, "keyboard_search": long});
    assert!(matches!(
        WorkspaceSettings::from_json(value),
        Err(SettingsError::Invalid(_))
    ));
}
