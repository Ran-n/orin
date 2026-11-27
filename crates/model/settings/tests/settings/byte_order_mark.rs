// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/21 22:28:10.685279
//+ Revised: 	2026/11/21 22:28:10.685279
// -----------------------------------------------------------------------------

//! Settings files that start with a UTF-8 byte order mark, as Windows tools write them.

use super::*;

#[test]
fn regression_a_file_saved_with_a_byte_order_mark_still_loads() {
    // Windows PowerShell's `Set-Content -Encoding utf8` and Notepad start the file with one.
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    fs::write(
        store.path(),
        b"\xEF\xBB\xBF{\"schema_version\":3,\"project\":\"C:\\\\work\"}\r\n",
    )
    .unwrap();

    let loaded = store.load().unwrap();

    assert_eq!(loaded.project, Some(PathBuf::from("C:\\work")));
}

#[test]
fn a_byte_order_mark_alone_is_still_unreadable() {
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    fs::write(store.path(), b"\xEF\xBB\xBF").unwrap();

    assert!(store.load().is_err());
}

#[test]
fn saving_over_a_file_with_a_byte_order_mark_writes_plain_utf8() {
    let directory = TempDir::new().unwrap();
    let store = SettingsStore::new(directory.path().join("workspace.json"));
    fs::write(store.path(), b"\xEF\xBB\xBF{\"schema_version\":3}").unwrap();

    store.save(&fixed_settings()).unwrap();

    assert!(fs::read(store.path()).unwrap().starts_with(b"{"));
}
