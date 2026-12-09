// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:36.116678
//+ Revised: 	2026/11/30 03:59:36.116678
// -----------------------------------------------------------------------------

//! The preferences' sync in the window, against the stand-in: a sign-in to an empty account fills
//! it; one to an account with preferences applies them and offers "Keep this computer's instead",
//! also after a restart; a change is sent once the changes stop and a window resize isn't one;
//! the switch off sends nothing; a sign-out forgets what was synced.

use super::{Window, window};
use crate::{orin_account::OrinAccount, shared::Shared};
use gpui::{Entity, TestAppContext};
use orin_account::{SyncNotice, SyncStatus, testing::FakeService};
use orin_credentials::memory::MemoryStore;
use orin_settings::{AccountSettings, Theme, WorkspaceSettings};
use serde_json::json;
use std::{sync::Arc, time::Duration};

const PASSWORD: &str = super::PASSWORD;

fn service() -> FakeService {
    let service = FakeService::start();
    service.add_account("orin_user", PASSWORD);
    service
}

fn change(
    shared: &Entity<Shared>,
    cx: &mut TestAppContext,
    edit: impl FnOnce(&mut WorkspaceSettings),
) {
    shared.update(cx, |shared, cx| shared.edit(cx, edit));
    cx.run_until_parked();
}

fn status(window: &Window, cx: &mut TestAppContext) -> SyncStatus {
    window
        .account
        .read_with(cx, |account, _| account.syncer().status().clone())
}

fn theme(window: &Window, cx: &mut TestAppContext) -> Theme {
    window
        .shared
        .read_with(cx, |shared, _| shared.settings.appearance.theme)
}

#[gpui::test]
fn component_a_sign_in_to_an_empty_account_fills_it(cx: &mut TestAppContext) {
    let (service, folder) = (service(), tempfile::tempdir().unwrap());
    let store = Arc::new(MemoryStore::default());
    let window = window(
        &service,
        AccountSettings::default(),
        (&store, folder.path()),
        cx,
    );
    window.signed_in(cx);
    assert_eq!(status(&window, cx), SyncStatus::Synced);
    let (revision, document) = service.preferences("orin_user");
    assert_eq!(
        (revision, &document.unwrap()["theme"]),
        (1, &json!("gruvbox_dark"))
    );
    assert_eq!(window.kept(cx).revision, Some(1));
}

#[gpui::test]
fn component_the_accounts_preferences_apply_and_this_computers_come_back(cx: &mut TestAppContext) {
    let (service, folder) = (service(), tempfile::tempdir().unwrap());
    service.set_preferences("orin_user", json!({"schema": 1, "theme": "light"}));
    let store = Arc::new(MemoryStore::default());
    let first = window(
        &service,
        AccountSettings::default(),
        (&store, folder.path()),
        cx,
    );
    first.signed_in(cx);
    assert_eq!(theme(&first, cx), Theme::Light);
    let notice = first.account.read_with(cx, |account, cx| {
        account.syncer().notice(&account.shared.read(cx).settings)
    });
    assert_eq!(notice, Some(SyncNotice::Applied));
    // After a restart the button still works: this computer's are kept in the settings.
    let kept = first.kept(cx);
    let second = window(&service, kept, (&store, folder.path()), cx);
    second.account.update(cx, OrinAccount::check_at_start);
    second.settle(cx);
    second.account.update(cx, OrinAccount::keep_this_computers);
    second.settle(cx);
    assert_eq!(theme(&second, cx), Theme::GruvboxDark);
    assert_eq!(
        service.preferences("orin_user").1.unwrap()["theme"],
        json!("gruvbox_dark")
    );
    assert!(second.kept(cx).before_sync.is_none());
}

#[gpui::test]
fn component_a_change_is_sent_once_the_changes_stop_and_a_resize_is_not_one(
    cx: &mut TestAppContext,
) {
    let (service, folder) = (service(), tempfile::tempdir().unwrap());
    let store = Arc::new(MemoryStore::default());
    let window = window(
        &service,
        AccountSettings::default(),
        (&store, folder.path()),
        cx,
    );
    window.signed_in(cx);
    let before = service.routes().len();
    change(&window.shared, cx, |settings| settings.width = 1500.0);
    cx.executor().advance_clock(Duration::from_secs(5));
    window.settle(cx);
    assert_eq!(service.routes().len(), before, "a resize sends nothing");
    change(&window.shared, cx, |settings| {
        settings.appearance.theme = Theme::Dark
    });
    cx.executor().advance_clock(Duration::from_secs(2));
    cx.run_until_parked();
    assert_eq!(
        service.routes().len(),
        before,
        "it waits for the changes to stop"
    );
    cx.executor().advance_clock(Duration::from_secs(2));
    window.settle(cx);
    assert_eq!(service.routes()[before..], ["PUT /v1/preferences"]);
    assert_eq!(
        service.preferences("orin_user").1.unwrap()["theme"],
        json!("dark")
    );
}

#[gpui::test]
fn component_the_switch_off_sends_nothing_and_a_sign_out_forgets(cx: &mut TestAppContext) {
    let (service, folder) = (service(), tempfile::tempdir().unwrap());
    let store = Arc::new(MemoryStore::default());
    let window = window(
        &service,
        AccountSettings::default(),
        (&store, folder.path()),
        cx,
    );
    window.signed_in(cx);
    window.account.update(cx, OrinAccount::toggle_sync);
    assert_eq!(status(&window, cx), SyncStatus::Off);
    let before = service.routes().len();
    change(&window.shared, cx, |settings| {
        settings.appearance.theme = Theme::Dark
    });
    cx.executor().advance_clock(Duration::from_secs(5));
    window.settle(cx);
    assert_eq!(service.routes().len(), before);
    assert!(!window.kept(cx).sync, "remembered on this computer");
    window.account.update(cx, |account, cx| {
        account.start(orin_account::Job::SignOut, cx)
    });
    window.settle(cx);
    let kept = window.kept(cx);
    assert_eq!((kept.base, kept.revision), (None, None));
    assert_eq!(theme(&window, cx), Theme::Dark, "the preferences stay here");
}
