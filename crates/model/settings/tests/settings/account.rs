// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:59.947008
//+ Revised: 	2026/11/30 03:59:39.823181
// -----------------------------------------------------------------------------

//! The Orin account's username, display name and picture revision: older files load signed out, a
//! sign-in round-trips, a damaged name is refused like any other damaged setting, and a save leaves
//! out one the file can't hold.

use super::*;
use orin_settings::{AccountSettings, MAX_ACCOUNT_NAME, MAX_DISPLAY_NAME};

#[path = "account/sync.rs"]
mod sync;

fn named(username: &str) -> WorkspaceSettings {
    WorkspaceSettings {
        account: AccountSettings {
            username: Some(username.to_owned()),
            ..AccountSettings::default()
        },
        ..WorkspaceSettings::default()
    }
}

#[test]
fn a_file_without_an_account_loads_signed_out() {
    let settings = WorkspaceSettings::from_json(serde_json::json!({"schema_version": 3})).unwrap();
    assert_eq!(settings.account, AccountSettings::default());
    let golden = include_str!("../golden/workspace-v3.json");
    let value: serde_json::Value = serde_json::from_str(golden).unwrap();
    assert!(
        value.get("account").is_none(),
        "the golden file predates accounts"
    );
}

#[test]
fn a_signed_in_username_survives_a_save() {
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    store.save(&named("orin_user")).unwrap();
    let loaded = store.load().unwrap();
    assert_eq!(loaded.account.username.as_deref(), Some("orin_user"));
}

#[test]
fn a_username_at_its_limit_is_kept_and_one_past_it_is_refused() {
    let longest = "a".repeat(MAX_ACCOUNT_NAME);
    assert!(named(&longest).validate().is_ok());
    let too_long = "a".repeat(MAX_ACCOUNT_NAME + 1);
    assert!(matches!(
        named(&too_long).validate(),
        Err(SettingsError::Invalid("account"))
    ));
    assert!(named("").validate().is_err());
    assert!(named("line\nbreak").validate().is_err());
}

#[test]
fn a_save_leaves_out_a_username_the_file_cant_hold() {
    let savable = named(&"a".repeat(MAX_ACCOUNT_NAME + 1)).savable();
    assert_eq!(savable.account.username, None);
    assert!(savable.validate().is_ok());
    assert_eq!(
        named("kept").savable().account.username.as_deref(),
        Some("kept")
    );
}

#[test]
fn the_display_name_and_picture_revision_survive_a_save() {
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    let mut settings = named("orin_user");
    settings.account.display_name = Some("Ran Hash".into());
    settings.account.picture_revision = Some(7);
    store.save(&settings).unwrap();
    let loaded = store.load().unwrap();
    assert_eq!(loaded.account, settings.account);
    let saved = std::fs::read_to_string(directory.path().join("workspace.json")).unwrap();
    assert!(
        !saved.contains("png"),
        "the picture itself is never in the file"
    );
}

#[test]
fn a_display_name_past_its_limit_is_refused_and_left_out_of_a_save() {
    let mut settings = named("orin_user");
    settings.account.display_name = Some("x".repeat(MAX_DISPLAY_NAME));
    assert!(settings.validate().is_ok());
    settings.account.display_name = Some("x".repeat(MAX_DISPLAY_NAME + 1));
    settings.account.picture_revision = Some(3);
    assert!(settings.validate().is_err());
    let savable = settings.savable();
    assert_eq!(savable.account, AccountSettings::default());
    assert!(savable.validate().is_ok());
}
