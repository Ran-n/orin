// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:34.645634
//+ Revised: 	2026/11/30 04:15:47.512077
// -----------------------------------------------------------------------------

//! The sync around the window and the quit: the window regained, a layout waiting while the
//! window can't switch, the last change sent at quit, a change the last run didn't send, and
//! signing out.

use super::{REFETCH, SyncAnswer, SyncJob, Syncer, saved, stored, synced};
use crate::preferences::{Stored, System, Window};
use orin_settings::{LayoutKind, Theme};
use serde_json::json;
use std::time::{Duration, Instant};

#[test]
fn unit_a_synced_layout_waits_while_the_window_cant_switch() {
    let now = Instant::now();
    let (mut syncer, mut settings) = synced(now);
    let mut theirs = settings.account.base.clone().unwrap();
    theirs["layout"] = json!("workbench");
    syncer.set_layout(Window::Busy);
    assert_eq!(
        syncer.focused(&settings, now + REFETCH),
        Some(SyncJob::Fetch)
    );
    assert_eq!(
        syncer.answered(stored(2, Some(theirs)), &mut settings, now),
        None
    );
    assert_eq!(settings.layout.kind, LayoutKind::Supervisor);
    assert!(syncer.layout_waiting());
    settings.appearance.theme = Theme::Dark;
    syncer.changed(&settings, now);
    let (_, document) = saved(syncer.last_send(&settings));
    assert_eq!(
        document["layout"],
        json!("workbench"),
        "the account keeps its layout"
    );
    assert!(!syncer.release_layout(&mut settings), "still busy");
    syncer.set_layout(Window::Free);
    assert!(syncer.release_layout(&mut settings));
    assert_eq!(settings.layout.kind, LayoutKind::Workbench);
    assert!(
        !syncer.changed(&settings, now),
        "the switch is not a change to send"
    );
}

#[test]
fn unit_a_change_not_sent_before_quitting_is_sent_at_the_next_start() {
    let now = Instant::now();
    let (_, mut settings) = synced(now);
    settings.appearance.theme = Theme::Dark;
    let mut syncer = Syncer::new(&settings, System::Windows);
    syncer.start(&settings, now);
    let unchanged = SyncAnswer::Fetched(Stored {
        revision: 1,
        document: settings.account.base.clone(),
    });
    let (_, document) = saved(syncer.answered(unchanged, &mut settings, now));
    assert_eq!(document["theme"], json!("dark"));
}

#[test]
fn unit_the_window_regained_fetches_again_after_5_minutes() {
    let now = Instant::now();
    let mut settings = orin_settings::WorkspaceSettings::default();
    settings.account.username = Some("orin_user".into());
    let mut fresh = Syncer::new(&settings, System::Windows);
    assert_eq!(
        fresh.focused(&settings, now),
        None,
        "start-up fetches, not the focus"
    );
    let (mut syncer, settings) = synced(now);
    assert_eq!(
        syncer.focused(&settings, now + Duration::from_secs(60)),
        None
    );
    assert_eq!(
        syncer.focused(&settings, now + REFETCH),
        Some(SyncJob::Fetch)
    );
}

#[test]
fn unit_quitting_sends_a_change_not_sent_yet() {
    let now = Instant::now();
    let (mut syncer, mut settings) = synced(now);
    assert_eq!(syncer.last_send(&settings), None);
    settings.markdown_preview = !settings.markdown_preview;
    syncer.changed(&settings, now);
    let (_, document) = saved(syncer.last_send(&settings));
    assert_eq!(
        document["markdown_preview"],
        json!(settings.markdown_preview)
    );
}

#[test]
fn unit_signing_out_forgets_what_was_synced_and_keeps_the_preferences() {
    let now = Instant::now();
    let (mut syncer, mut settings) = synced(now);
    settings.appearance.theme = Theme::Light;
    syncer.signed_out(&mut settings);
    assert!(settings.account.base.is_none() && settings.account.revision.is_none());
    assert_eq!(settings.appearance.theme, Theme::Light);
}
