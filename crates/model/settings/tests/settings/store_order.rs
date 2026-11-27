// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 04:47:47.279028
//+ Revised: 	2026/11/24 07:48:01.108298
// -----------------------------------------------------------------------------

//! Ordering of saves through one store: a write that stalled before it committed can't land after
//! a newer one, and identical settings never undo a newer write.

use super::*;

fn newer() -> WorkspaceSettings {
    WorkspaceSettings {
        find: FindSettings {
            query: "newer".into(),
            ..FindSettings::default()
        },
        ..fixed_settings()
    }
}

fn store_with_fixed() -> (TempDir, SettingsStore) {
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    store.save(&fixed_settings()).unwrap();
    (directory, store)
}

#[test]
fn regression_a_stalled_earlier_save_cannot_land_after_a_newer_one() {
    let (_directory, store) = store_with_fixed();
    // Write 1 is staged and then stalls before it commits.
    let stalled = store.stage(&fixed_settings()).unwrap();
    assert!(
        store.save_as(2, &newer()).unwrap(),
        "the newer write commits"
    );
    assert!(
        !stalled.commit(Some(1)).unwrap(),
        "the stalled write is refused"
    );
    assert_eq!(store.load().unwrap(), newer());
}

#[test]
fn regression_identical_settings_do_not_let_a_stale_write_undo_them() {
    let (_directory, store) = store_with_fixed();
    // Write 2 wants newer settings and stalls. Write 3 wants what the file already holds.
    let stalled = store.stage(&newer()).unwrap();
    assert!(store.save_as(3, &fixed_settings()).unwrap());
    assert!(!stalled.commit(Some(2)).unwrap());
    assert_eq!(store.load().unwrap(), fixed_settings());
}

#[test]
fn unit_a_generation_may_be_committed_again_and_clones_share_the_order() {
    let (_directory, store) = store_with_fixed();
    let clone = store.clone();
    assert!(store.save_as(4, &newer()).unwrap());
    assert!(
        store.save_as(4, &fixed_settings()).unwrap(),
        "the same number is not superseded"
    );
    assert!(
        !clone.save_as(3, &newer()).unwrap(),
        "a clone sees the newest generation"
    );
    assert_eq!(store.load().unwrap(), fixed_settings());
}

#[test]
fn unit_a_refused_staged_save_leaves_no_temporary_file() {
    let (directory, store) = store_with_fixed();
    let stalled = store.stage(&newer()).unwrap();
    assert!(store.save_as(5, &newer()).unwrap());
    assert!(!stalled.commit(Some(4)).unwrap());
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
}
