// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:35.661767
//+ Revised: 	2026/11/30 03:59:35.661767
// -----------------------------------------------------------------------------

//! The preferences' sync as the file keeps it: on in an older file, off kept even signed out, the
//! revision and documents round-tripping, and a document past 32 KiB or not an object refused
//! and left out of a save, which starts the sync over.

use super::*;
use orin_settings::MAX_SYNCED_DOCUMENT;
use serde_json::json;

#[test]
fn an_older_file_syncs_and_a_signed_out_file_keeps_the_switch_off() {
    let settings = WorkspaceSettings::from_json(json!({"schema_version": 3})).unwrap();
    assert!(settings.account.sync);
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    let mut off = WorkspaceSettings::default();
    off.account.sync = false;
    store.save(&off).unwrap();
    assert!(!store.load().unwrap().account.sync);
    store.save(&WorkspaceSettings::default()).unwrap();
    let saved = std::fs::read_to_string(directory.path().join("workspace.json")).unwrap();
    assert!(!saved.contains("account"), "nothing to keep: {saved}");
}

#[test]
fn the_revision_and_the_synced_documents_survive_a_save() {
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    let mut settings = named("orin_user");
    settings.account.revision = Some(4);
    settings.account.base = Some(json!({"schema": 1, "theme": "light"}));
    settings.account.before_sync = Some(json!({"schema": 1, "theme": "dark"}));
    store.save(&settings).unwrap();
    assert_eq!(store.load().unwrap().account, settings.account);
}

#[test]
fn a_synced_document_too_large_or_not_an_object_is_refused_and_left_out() {
    let mut settings = named("orin_user");
    let fits = "x".repeat(MAX_SYNCED_DOCUMENT - 16);
    settings.account.base = Some(json!({"t": fits}));
    assert!(settings.validate().is_ok());
    settings.account.base = Some(json!({"t": "x".repeat(MAX_SYNCED_DOCUMENT)}));
    settings.account.revision = Some(4);
    assert!(matches!(
        settings.validate(),
        Err(SettingsError::Invalid("account"))
    ));
    let savable = settings.savable();
    assert_eq!(
        (savable.account.base, savable.account.revision),
        (None, None)
    );
    assert_eq!(savable.account.username.as_deref(), Some("orin_user"));
    let mut settings = named("orin_user");
    settings.account.before_sync = Some(json!([1, 2]));
    assert!(settings.validate().is_err());
    assert_eq!(settings.savable().account.before_sync, None);
}
