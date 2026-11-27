// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 04:58:45.015891
//+ Revised: 	2026/11/24 05:49:12.273866
// -----------------------------------------------------------------------------

//! The last settings save at quit is ordered after the writes already made, so an older final
//! save never overwrites newer settings.

use super::SAVE_TIME;
use super::tests::cleanup;
use orin_settings::{SettingsStore, WorkspaceSettings};
use std::time::Duration;

#[test]
fn regression_a_final_save_older_than_a_newer_write_leaves_the_newer_settings() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let cleanup = cleanup(folder.path());
    let newer = WorkspaceSettings {
        width: 4321.,
        ..WorkspaceSettings::default()
    };
    cleanup
        .writer
        .write(7, &newer)
        .expect("the newer settings are written");
    cleanup.run(SAVE_TIME + Duration::from_millis(300));
    let saved = SettingsStore::new(folder.path().join("settings.json"))
        .load()
        .expect("the settings are readable");
    assert_eq!(saved.width, 4321., "the older final save was superseded");
}
