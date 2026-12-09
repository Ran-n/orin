// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:36.795362
//+ Revised: 	2026/11/30 03:59:36.795362
// -----------------------------------------------------------------------------

//! The last preferences change at quit: sent when the service answers, and never holding the quit
//! past its limit when the service hangs.

use super::cleanup;
use crate::events;
use orin_account::{
    AccountClient, Job, SyncJob, Worker,
    testing::{FakeService, Fault},
    wire::Credentials,
};
use orin_credentials::memory::MemoryStore;
use orin_ui_account::orin_account::AccountThread;
use serde_json::json;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

const PASSWORD: &str = "correct horse battery";

/// The account thread of a computer signed in to `service`.
fn signed_in(service: &FakeService) -> AccountThread {
    service.add_account("orin_user", PASSWORD);
    let store = Arc::new(MemoryStore::default());
    let mut worker = Worker::new(AccountClient::new(&service.endpoint()), store);
    let credentials = Credentials {
        username: "orin_user".into(),
        password: orin_account::Secret::new(PASSWORD),
        device_name: "Test computer".into(),
    };
    worker.run(Job::SignIn(credentials), &|| false);
    AccountThread::spawn(worker, events::channel().0).expect("the account thread")
}

fn last_change() -> SyncJob {
    SyncJob::Save {
        revision: 0,
        document: json!({"schema": 1, "theme": "light"}),
    }
}

#[test]
fn integration_the_last_preferences_change_is_sent_at_quit() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let service = FakeService::start();
    let mut cleanup = cleanup(folder.path());
    cleanup.account = Some(signed_in(&service));
    cleanup.last_sync = Some(last_change());
    cleanup.run(Duration::from_secs(5));
    let (revision, document) = service.preferences("orin_user");
    assert_eq!(
        (revision, document.unwrap()["theme"].clone()),
        (1, json!("light"))
    );
}

#[test]
fn regression_a_hung_service_does_not_hold_the_quit() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let service = FakeService::start();
    let thread = signed_in(&service);
    service.fail("PUT /v1/preferences", Fault::Hang);
    let mut cleanup = cleanup(folder.path());
    cleanup.account = Some(thread);
    cleanup.last_sync = Some(last_change());
    let started = Instant::now();
    cleanup.run(Duration::from_secs(2));
    assert!(
        started.elapsed() < Duration::from_secs(4),
        "{:?}",
        started.elapsed()
    );
    assert!(
        folder.path().join("settings.json").exists(),
        "the settings were still saved"
    );
}
