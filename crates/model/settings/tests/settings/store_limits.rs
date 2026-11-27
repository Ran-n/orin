// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 04:30:00.510050
//+ Revised: 	2026/11/25 19:50:55.473295
// -----------------------------------------------------------------------------

//! The size limit of the settings file: what is refused, what is kept, and that a save and a load
//! agree on it.

use super::*;

#[test]
fn oversized_files_and_directory_paths_report_errors() {
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    fs::write(store.path(), vec![b' '; 1024 * 1024 + 1]).unwrap();
    assert!(matches!(store.load(), Err(SettingsError::Invalid(_))));
    let directory_store = SettingsStore::new(directory.path());
    assert!(directory_store.load().is_err());
    assert!(directory_store.save(&WorkspaceSettings::default()).is_err());
    assert!(directory.path().is_dir());
}

#[test]
fn regression_oversized_save_preserves_readable_settings_and_leaves_no_temp_files() {
    // Saving used to succeed with a file that the next load refused as too large.
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    store.save(&fixed_settings()).unwrap();
    let original = fs::read(store.path()).unwrap();
    let settings = settings_with_tabs(300);
    assert!(matches!(
        store.save(&settings),
        Err(SettingsError::Invalid(_))
    ));
    assert_eq!(fs::read(store.path()).unwrap(), original);
    assert_eq!(store.load().unwrap(), fixed_settings());
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
    let fresh = SettingsStore::new(directory.path().join("absent.json"));
    assert!(fresh.save(&settings).is_err());
    assert!(!fresh.path().exists());
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
}

/// Settings whose first tab group holds `count` paths of the longest length the file keeps.
fn settings_with_tabs(count: usize) -> WorkspaceSettings {
    let mut settings = WorkspaceSettings::default();
    settings.layout.workbench.groups.tabs[0] = vec![PathBuf::from("x".repeat(4_096)); count];
    settings
}

#[test]
fn contract_settings_save_and_load_agree_on_the_size_limit() {
    // The largest list that saves is the largest that loads, and one more is refused whole.
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    let mut count = 1;
    while store.save(&settings_with_tabs(count + 1)).is_ok() {
        count += 1;
    }
    let largest = settings_with_tabs(count);
    store.save(&largest).unwrap();
    assert!(fs::metadata(store.path()).unwrap().len() <= 1024 * 1024);
    assert_eq!(store.load().unwrap(), largest);
    let original = fs::read(store.path()).unwrap();
    assert!(store.save(&settings_with_tabs(count + 1)).is_err());
    assert_eq!(fs::read(store.path()).unwrap(), original);
}

#[test]
fn regression_an_oversized_save_writes_nothing_at_all() {
    // It was written out, piece by piece, before its size was looked at.
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("absent/workspace.json"));
    let refused = store.stage(&settings_with_tabs(300));
    assert!(matches!(refused, Err(SettingsError::Invalid(_))));
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 0);
}
