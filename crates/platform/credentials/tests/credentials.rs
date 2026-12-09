// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:28:00.270321
//+ Revised: 	2026/11/30 01:00:26.103597
// -----------------------------------------------------------------------------

//! The stores: the in-memory one keeps, replaces and forgets a secret, and acts as a system with no
//! store when asked to; the test driver's file keeps it for the next store on the same file, and
//! says a damaged file failed; an ignored `live` test does the same in this system's real store, and
//! cleans up after itself.

use orin_credentials::{
    CredentialStore, StoreError, SystemStore,
    file::FileStore,
    memory::{Availability, MemoryStore},
};

/// Write, replace, read and delete `key` in `store`, which must not hold it at the start.
fn round_trip(store: &dyn CredentialStore, key: &str) {
    assert_eq!(store.read(key), Ok(None));
    store.write(key, "first").unwrap();
    store.write(key, "second").unwrap();
    assert_eq!(store.read(key).unwrap().as_deref(), Some("second"));
    store.delete(key).unwrap();
    assert_eq!(store.read(key), Ok(None));
    // Forgetting what is already gone is no error.
    store.delete(key).unwrap();
}

#[test]
fn unit_memory_keeps_replaces_and_forgets_a_secret() {
    round_trip(&MemoryStore::default(), "token");
}

#[test]
fn unit_memory_keeps_each_key_apart() {
    let store = MemoryStore::default();
    store.write("one", "a").unwrap();
    store.write("two", "b").unwrap();
    store.delete("one").unwrap();
    assert_eq!(store.read("two").unwrap().as_deref(), Some("b"));
}

#[test]
fn integration_a_file_store_keeps_a_secret_for_the_next_run() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("credentials.json");
    round_trip(&FileStore::new(&path), "token");
    FileStore::new(&path).write("token", "kept").unwrap();
    FileStore::new(&path).write("other", "apart").unwrap();
    let next = FileStore::new(&path);
    assert_eq!(next.read("token").unwrap().as_deref(), Some("kept"));
    assert_eq!(next.read("other").unwrap().as_deref(), Some("apart"));
}

#[test]
fn integration_a_damaged_file_store_fails_and_is_not_overwritten() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("credentials.json");
    std::fs::write(&path, "not json").unwrap();
    let store = FileStore::new(&path);
    assert!(matches!(store.read("token"), Err(StoreError::Failed(_))));
    assert!(matches!(
        store.write("token", "x"),
        Err(StoreError::Failed(_))
    ));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "not json");
}

#[test]
fn unit_an_unavailable_store_refuses_everything_as_unavailable() {
    let store = MemoryStore::new(Availability::Unavailable);
    assert!(matches!(
        store.read("token"),
        Err(StoreError::Unavailable(_))
    ));
    assert!(matches!(
        store.write("token", "secret"),
        Err(StoreError::Unavailable(_))
    ));
    assert!(matches!(
        store.delete("token"),
        Err(StoreError::Unavailable(_))
    ));
}

#[test]
fn unit_a_refusal_never_holds_the_secret() {
    let store = MemoryStore::new(Availability::Unavailable);
    let error = store.write("token", "hunter2-secret").unwrap_err();
    assert!(!error.to_string().contains("hunter2"), "{error}");
}

/// Writes to this system's real store under a service of its own, and deletes it again.
#[test]
#[ignore = "live: uses this system's real credential store"]
fn live_the_system_store_keeps_and_forgets_a_secret() {
    let store = SystemStore::new("Orin live test");
    let key = format!("live-test-{}", std::process::id());
    let checked = std::panic::catch_unwind(|| round_trip(&store, &key));
    // Whatever happened, nothing is left behind.
    store.delete(&key).unwrap();
    checked.unwrap();
}
