// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:34.728794
//+ Revised: 	2026/11/30 03:59:34.728794
// -----------------------------------------------------------------------------

//! The sync's states with a made-up clock: the first sync replaces and keeps this computer's
//! preferences, a change waits 3 s, a conflict merges and sends again, a failure retries after 1,
//! 5, then 30 minutes, a newer Orin's document pauses, and the choices on the card.

use super::{QUIET, REFETCH, SyncAnswer, SyncJob, SyncStatus, Syncer};
use crate::{
    AccountError, Code,
    preferences::{Stored, System},
};
use orin_settings::{Theme, WorkspaceSettings};
use serde_json::{Value, json};
use std::time::{Duration, Instant};

fn signed_in() -> WorkspaceSettings {
    let mut settings = WorkspaceSettings::default();
    settings.account.username = Some("orin_user".into());
    settings
}

fn stored(revision: u64, document: Option<Value>) -> SyncAnswer {
    SyncAnswer::Fetched(Stored { revision, document })
}

fn saved(job: Option<SyncJob>) -> (u64, Value) {
    match job {
        Some(SyncJob::Save { revision, document }) => (revision, document),
        other => panic!("expected a save, got {other:?}"),
    }
}

/// Signed in and synced at revision 1 with this computer's own preferences.
fn synced(now: Instant) -> (Syncer, WorkspaceSettings) {
    let mut settings = signed_in();
    let mut syncer = Syncer::new(&settings, System::Windows);
    assert_eq!(syncer.start(&settings, now), Some(SyncJob::Fetch));
    let (revision, _) = saved(syncer.answered(stored(0, None), &mut settings, now));
    assert_eq!(revision, 0);
    assert_eq!(
        syncer.answered(SyncAnswer::Saved(1), &mut settings, now),
        None
    );
    (syncer, settings)
}

#[test]
fn unit_an_empty_account_takes_this_computers_preferences() {
    let now = Instant::now();
    let (syncer, settings) = synced(now);
    assert_eq!(syncer.status(), &SyncStatus::Synced);
    assert_eq!(settings.account.revision, Some(1));
    assert_eq!(
        settings.account.base.as_ref().unwrap()["theme"],
        json!("gruvbox_dark")
    );
    assert!(settings.account.before_sync.is_none());
}

#[test]
fn unit_the_first_sync_applies_the_accounts_and_keeps_this_computers() {
    let now = Instant::now();
    let mut settings = signed_in();
    let mut syncer = Syncer::new(&settings, System::Windows);
    syncer.start(&settings, now);
    let remote = json!({"schema": 1, "theme": "light"});
    assert_eq!(
        syncer.answered(stored(4, Some(remote)), &mut settings, now),
        None
    );
    assert_eq!(settings.appearance.theme, Theme::Light);
    assert_eq!(settings.account.revision, Some(4));
    assert!(syncer.notice(&settings).is_some());
    assert!(
        !syncer.changed(&settings, now),
        "what was applied is not a change to send"
    );
    let (revision, document) = saved(syncer.keep_this_computers(&mut settings, now));
    assert_eq!((revision, &document["theme"]), (4, &json!("gruvbox_dark")));
    assert_eq!(settings.appearance.theme, Theme::GruvboxDark);
    assert!(syncer.notice(&settings).is_none());
}

#[test]
fn unit_a_change_is_sent_once_the_changes_stop_for_3_seconds() {
    let start = Instant::now();
    let (mut syncer, mut settings) = synced(start);
    settings.appearance.theme = Theme::Dark;
    assert!(syncer.changed(&settings, start));
    let later = start + Duration::from_secs(2);
    settings.appearance.text_size = 14.0;
    assert!(syncer.changed(&settings, later));
    assert_eq!(syncer.tick(&settings, later + Duration::from_secs(2)), None);
    assert_eq!(syncer.next_wake(), Some(later + QUIET));
    let (revision, document) = saved(syncer.tick(&settings, later + QUIET));
    assert_eq!(revision, 1);
    assert_eq!(
        (&document["theme"], &document["text_size"]),
        (&json!("dark"), &json!(14.0))
    );
}

#[test]
fn unit_a_conflict_is_merged_and_sent_again() {
    let now = Instant::now();
    let (mut syncer, mut settings) = synced(now);
    settings.appearance.theme = Theme::Dark;
    syncer.changed(&settings, now);
    saved(syncer.tick(&settings, now + QUIET));
    let mut theirs = settings.account.base.clone().unwrap();
    theirs["layout"] = json!("workbench");
    let conflict = SyncAnswer::Conflict(Stored {
        revision: 2,
        document: Some(theirs),
    });
    let (revision, document) = saved(syncer.answered(conflict, &mut settings, now));
    assert_eq!(revision, 2);
    assert_eq!(
        (&document["theme"], &document["layout"]),
        (&json!("dark"), &json!("workbench"))
    );
    assert_eq!(settings.layout.kind, orin_settings::LayoutKind::Workbench);
}

#[test]
fn unit_a_failure_is_retried_after_1_5_then_30_minutes() {
    let now = Instant::now();
    let mut settings = signed_in();
    let mut syncer = Syncer::new(&settings, System::Windows);
    let mut at = now;
    for minutes in [1, 5, 30, 30] {
        assert_eq!(
            syncer
                .tick(&settings, at)
                .or_else(|| syncer.start(&settings, at)),
            Some(SyncJob::Fetch)
        );
        let failure = SyncAnswer::Failed(AccountError::Unreachable("refused".into()));
        syncer.answered(failure, &mut settings, at);
        assert_eq!(syncer.status(), &SyncStatus::Offline);
        let wait = Duration::from_secs(minutes * 60);
        assert_eq!(syncer.next_wake(), Some(at + wait));
        at += wait;
    }
    let refused = SyncAnswer::Failed(AccountError::Service(Code::Internal));
    syncer.tick(&settings, at);
    syncer.answered(refused, &mut settings, at);
    assert!(matches!(syncer.status(), SyncStatus::Failed(_)));
    assert_eq!(syncer.retry_now(&settings, at), Some(SyncJob::Fetch));
}

#[test]
fn unit_a_newer_orins_document_pauses_the_sync() {
    let now = Instant::now();
    let mut settings = signed_in();
    let mut syncer = Syncer::new(&settings, System::Windows);
    syncer.start(&settings, now);
    let newer = json!({"schema": 2, "theme": "light"});
    assert_eq!(
        syncer.answered(stored(3, Some(newer)), &mut settings, now),
        None
    );
    assert_eq!(syncer.status(), &SyncStatus::Paused);
    assert_eq!(settings.appearance.theme, Theme::GruvboxDark);
    settings.appearance.theme = Theme::Dark;
    assert!(!syncer.changed(&settings, now));
}

#[test]
fn unit_the_switch_off_sends_nothing_and_delete_forgets() {
    let now = Instant::now();
    let (mut syncer, mut settings) = synced(now);
    syncer.turn_off(&mut settings);
    settings.appearance.theme = Theme::Dark;
    assert!(!syncer.changed(&settings, now));
    assert_eq!(syncer.last_send(&settings), None);
    assert_eq!(syncer.delete(&mut settings), SyncJob::Delete);
    assert!(settings.account.base.is_none() && settings.account.revision.is_none());
    assert_eq!(
        syncer.answered(SyncAnswer::Deleted, &mut settings, now),
        None
    );
    assert_eq!(syncer.turn_on(&mut settings, now), Some(SyncJob::Fetch));
}

mod later;
