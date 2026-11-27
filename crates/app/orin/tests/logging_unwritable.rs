// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 21:40:33.771541
//+ Revised: 	2026/11/17 21:40:33.771541
// -----------------------------------------------------------------------------

//! A log folder that can't be used still lets logging start: the app runs without a log file.

use std::fs;

#[test]
fn integration_init_succeeds_without_a_usable_log_folder() {
    let folder = tempfile::tempdir().unwrap();
    let not_a_folder = folder.path().join("file");
    fs::write(&not_a_folder, "").unwrap();
    orin::logging::init_in(Some(not_a_folder)).unwrap();
    assert!(orin::logging::log_path().is_none());
    tracing::info!("still logs to stderr");
}
