/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 00:31:18.029649
+ Revised: 	2026/12/10 00:31:18.029649
*/

//! The preferences sync's states that need no clock: a switched-off sync asks for nothing, a
//! second start while one runs is refused, a document too large to send fails the sync, and each
//! state and request has its name.

use orin_account::{
    AccountError, Code,
    preferences::{MAX_DOCUMENT, Stored, SyncAnswer, SyncJob, SyncStatus, Syncer, System},
};
use orin_settings::WorkspaceSettings;
use std::{collections::BTreeMap, time::Instant};

fn signed_in() -> WorkspaceSettings {
    let mut settings = WorkspaceSettings::default();
    settings.account.username = Some("orin_user".into());
    settings
}

#[test]
fn unit_a_sync_switched_off_is_off_and_asks_for_nothing() {
    let now = Instant::now();
    let mut settings = signed_in();
    settings.account.sync = false;
    let mut syncer = Syncer::new(&settings, System::Linux);
    assert_eq!(syncer.status(), &SyncStatus::Off);
    assert_eq!(syncer.start(&settings, now), None);
    assert_eq!(syncer.synced_at(), None);
    assert_eq!(syncer.next_wake(), None);
}

#[test]
fn unit_a_sync_switched_on_fetches_once_while_it_runs() {
    let now = Instant::now();
    let settings = signed_in();
    let mut syncer = Syncer::new(&settings, System::Windows);
    assert_eq!(syncer.status(), &SyncStatus::NotYet);
    assert_eq!(syncer.start(&settings, now), Some(SyncJob::Fetch));
    assert_eq!(syncer.status(), &SyncStatus::Busy);
    assert_eq!(
        syncer.start(&settings, now),
        None,
        "a fetch is already in flight"
    );
}

#[test]
fn unit_a_document_too_large_to_send_fails_the_sync_and_sends_nothing() {
    let now = Instant::now();
    let mut settings = signed_in();
    let huge = BTreeMap::from([("model".to_owned(), "m".repeat(MAX_DOCUMENT))]);
    settings.agent_options.insert("claude".into(), huge);
    let mut syncer = Syncer::new(&settings, System::Windows);
    assert_eq!(syncer.start(&settings, now), Some(SyncJob::Fetch));
    let sent = syncer.answered(
        SyncAnswer::Fetched(Stored {
            revision: 0,
            document: None,
        }),
        &mut settings,
        now,
    );
    assert_eq!(sent, None);
    assert_eq!(
        syncer.status(),
        &SyncStatus::Failed(AccountError::Service(Code::TooLarge))
    );
}

#[test]
fn unit_each_sync_status_has_its_name_in_the_test_driver() {
    let names = [
        (SyncStatus::Off, "off"),
        (SyncStatus::NotYet, "not_yet"),
        (SyncStatus::Busy, "busy"),
        (SyncStatus::Synced, "synced"),
        (SyncStatus::Offline, "offline"),
        (SyncStatus::Failed(AccountError::Unreadable), "failed"),
        (SyncStatus::Paused, "paused"),
    ];
    for (status, name) in names {
        assert_eq!(status.key(), name);
    }
}

#[test]
fn unit_each_sync_request_has_its_name_in_the_log() {
    let save = SyncJob::Save {
        revision: 1,
        document: serde_json::json!({}),
    };
    assert_eq!(SyncJob::Fetch.key(), "fetch_preferences");
    assert_eq!(save.key(), "save_preferences");
    assert_eq!(SyncJob::Delete.key(), "delete_preferences");
}
