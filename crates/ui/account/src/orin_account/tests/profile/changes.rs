// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:36.045192
//+ Revised: 	2026/11/30 03:59:36.045192
// -----------------------------------------------------------------------------

//! Changing the profile in the window: a chosen picture shown while it is sent, a failed upload
//! bringing the old one back with Retry, and a rename sent only when the name changed.

use super::{Window, picture_file, window};
use crate::orin_account::{OrinAccount, tests::sign_in};
use gpui::TestAppContext;
use orin_account::testing::{FakeService, Fault};
use orin_credentials::memory::MemoryStore;
use orin_settings::AccountSettings;
use std::{path::Path, sync::Arc};

/// A window signed in to `orin_user`, which has no picture yet, its devices listed.
fn signed_in(service: &FakeService, folder: &Path, cx: &mut TestAppContext) -> Window {
    service.add_account("orin_user", crate::orin_account::tests::PASSWORD);
    let store = Arc::new(MemoryStore::default());
    let window = window(service, AccountSettings::default(), (&store, folder), cx);
    window
        .account
        .update(cx, |account, cx| account.start(sign_in(), cx));
    window.deliver(cx);
    window.deliver(cx);
    window
}

/// Choose the picture of `rgb`, and take its two answers: prepared, then sent.
fn choose(window: &Window, (folder, name, rgb): (&Path, &str, [u8; 3]), cx: &mut TestAppContext) {
    let chosen = picture_file(folder, name, rgb);
    window
        .account
        .update(cx, |account, cx| account.take_picture(chosen, cx));
    window.deliver(cx);
    window.deliver(cx);
}

#[gpui::test]
fn component_a_chosen_picture_is_shown_while_it_is_sent(cx: &mut TestAppContext) {
    let (service, folder) = (FakeService::start(), tempfile::tempdir().unwrap());
    let window = signed_in(&service, folder.path(), cx);
    assert_eq!(window.face(cx), "letter");
    let chosen = picture_file(folder.path(), "chosen.png", [30, 160, 90]);
    window
        .account
        .update(cx, |account, cx| account.take_picture(chosen, cx));
    window.deliver(cx);
    assert_eq!(window.face(cx), "picture", "shown while it is sent");
    window.deliver(cx);
    assert_eq!(window.kept(cx).picture_revision, Some(1));
}

#[gpui::test]
fn component_a_failed_upload_brings_the_old_picture_back_and_retry_sends_it(
    cx: &mut TestAppContext,
) {
    let (service, folder) = (FakeService::start(), tempfile::tempdir().unwrap());
    let window = signed_in(&service, folder.path(), cx);
    choose(&window, (folder.path(), "chosen.png", [30, 160, 90]), cx);
    let busy = Fault::Answer {
        status: 503,
        code: "busy",
        retry_after: None,
    };
    service.fail("PUT /v1/account/picture", busy);
    choose(&window, (folder.path(), "second.png", [10, 10, 200]), cx);
    window.account.read_with(cx, |account, _| {
        let profile = account.profile();
        let shown = profile.picture().and_then(|picture| picture.revision);
        assert_eq!(shown, Some(1), "the old one is back");
        assert!(profile.can_retry());
        assert!(profile.notice().is_some());
    });
    service.heal("PUT /v1/account/picture");
    window.account.update(cx, OrinAccount::retry_profile);
    window.deliver(cx);
    assert_eq!(window.kept(cx).picture_revision, Some(2));
}

#[gpui::test]
fn component_a_rename_is_sent_and_kept(cx: &mut TestAppContext) {
    let (service, folder) = (FakeService::start(), tempfile::tempdir().unwrap());
    let window = signed_in(&service, folder.path(), cx);
    window
        .account
        .update(cx, |account, cx| account.rename("  Ran ", cx));
    window.deliver(cx);
    assert_eq!(service.display_name("orin_user").as_deref(), Some("Ran"));
    assert_eq!(window.kept(cx).display_name.as_deref(), Some("Ran"));
    let before = service.requests();
    window
        .account
        .update(cx, |account, cx| account.rename("Ran", cx));
    assert_eq!(
        service.requests(),
        before,
        "an unchanged name sends nothing"
    );
}
