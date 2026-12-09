// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:36.188802
//+ Revised: 	2026/11/30 03:59:36.188802
// -----------------------------------------------------------------------------

//! The profile in the window, against the stand-in: a sign-in fetches the account's name and
//! picture and keeps them for the next start, which draws the cached picture before any request;
//! signing out forgets the picture here and in the cache folder. The changes (a chosen picture, a
//! failed upload, a rename) are in `changes`.

use super::{PASSWORD, sign_in};
use crate::{
    avatar::Face,
    events::Event,
    orin_account::{AccountService, OrinAccount},
    shared::Shared,
};
use gpui::{AppContext, Entity, TestAppContext};
use orin_account::{Job, PictureCache, testing::FakeService};
use orin_credentials::{CredentialStore, memory::MemoryStore};
use orin_settings::{AccountSettings, WorkspaceSettings};
use std::{
    path::Path,
    sync::{Arc, mpsc},
    time::Duration,
};

pub(super) struct Window {
    shared: Entity<Shared>,
    pub(super) account: Entity<OrinAccount>,
    receiver: mpsc::Receiver<Event>,
}

/// A window on `service` with `kept` in its settings, a credential store and a cache folder.
pub(super) fn window(
    service: &FakeService,
    kept: AccountSettings,
    (store, cache): (&Arc<MemoryStore>, &Path),
    cx: &mut TestAppContext,
) -> Window {
    let settings = WorkspaceSettings {
        account: kept,
        ..WorkspaceSettings::default()
    };
    let shared = cx.new(|_| Shared::new(settings, None));
    let (sender, receiver) = crate::events::channel();
    let store: Arc<dyn CredentialStore> = store.clone();
    let parts = AccountService {
        endpoint: service.endpoint(),
        store,
        device_name: "Test computer".into(),
        cache: Some(PictureCache::new(cache)),
    };
    let account = cx.new(|cx| OrinAccount::new(shared.clone(), sender, parts, cx));
    Window {
        shared,
        account,
        receiver,
    }
}

impl Window {
    /// Hand the window the next sign-in or profile answer, as the shell does; the sync's answers
    /// on the way are handed over too.
    pub(super) fn deliver(&self, cx: &mut TestAppContext) {
        loop {
            let event = self
                .receiver
                .recv_timeout(Duration::from_secs(10))
                .expect("an answer");
            let sync = matches!(event, Event::OrinSync { .. });
            self.account
                .update(cx, |account, cx| account.hear(event, cx));
            cx.run_until_parked();
            if !sync {
                return;
            }
        }
    }

    /// Hand the window every answer until none comes for a moment.
    pub(super) fn settle(&self, cx: &mut TestAppContext) {
        while let Ok(event) = self.receiver.recv_timeout(Duration::from_millis(400)) {
            self.account
                .update(cx, |account, cx| account.hear(event, cx));
            cx.run_until_parked();
        }
    }

    pub(super) fn face(&self, cx: &mut TestAppContext) -> &'static str {
        self.account
            .read_with(cx, |account, _| match account.face() {
                Face::SignedOut => "signed_out",
                Face::Letter { .. } => "letter",
                Face::Picture(_) => "picture",
            })
    }

    pub(super) fn kept(&self, cx: &mut TestAppContext) -> AccountSettings {
        self.shared
            .read_with(cx, |shared, _| shared.settings.account.clone())
    }

    pub(super) fn signed_in(&self, cx: &mut TestAppContext) {
        self.account
            .update(cx, |account, cx| account.start(sign_in(), cx));
        // The sign-in, the devices, the picture it fetches, and the preferences synced.
        self.settle(cx);
    }
}

/// A picture file of 300 × 200 in `folder`.
pub(super) fn picture_file(folder: &Path, name: &str, rgb: [u8; 3]) -> std::path::PathBuf {
    let path = folder.join(name);
    image::RgbImage::from_pixel(300, 200, image::Rgb(rgb))
        .save(&path)
        .unwrap();
    path
}

fn prepared(folder: &Path) -> Vec<u8> {
    let bytes = std::fs::read(picture_file(folder, "other.png", [200, 40, 40])).unwrap();
    orin_account::picture::prepare(&bytes).unwrap()
}

#[gpui::test]
fn component_a_sign_in_shows_the_account_s_name_and_picture_and_keeps_them(
    cx: &mut TestAppContext,
) {
    let (service, folder) = (FakeService::start(), tempfile::tempdir().unwrap());
    service.add_account("orin_user", PASSWORD);
    service.set_profile("orin_user", Some("Ran Hash"), Some(prepared(folder.path())));
    let store = Arc::new(MemoryStore::default());
    let window = window(
        &service,
        AccountSettings::default(),
        (&store, folder.path()),
        cx,
    );
    window.signed_in(cx);
    assert_eq!(window.face(cx), "picture");
    let kept = window.kept(cx);
    assert_eq!(kept.display_name.as_deref(), Some("Ran Hash"));
    assert_eq!(kept.picture_revision, Some(1));
    let shown = window
        .account
        .read_with(cx, |account, _| account.shown_name().map(str::to_owned));
    assert_eq!(shown.as_deref(), Some("Ran Hash"));
    assert!(
        folder.path().join("picture-1.png").is_file(),
        "cached for the next start"
    );
}

#[gpui::test]
fn component_the_next_start_draws_the_cached_picture_before_any_request(cx: &mut TestAppContext) {
    let (service, folder) = (FakeService::start(), tempfile::tempdir().unwrap());
    service.add_account("orin_user", PASSWORD);
    service.set_profile("orin_user", None, Some(prepared(folder.path())));
    let store = Arc::new(MemoryStore::default());
    let first = window(
        &service,
        AccountSettings::default(),
        (&store, folder.path()),
        cx,
    );
    first.signed_in(cx);
    let kept = first.kept(cx);
    let before = service.requests();
    let second = window(&service, kept, (&store, folder.path()), cx);
    assert_eq!(second.face(cx), "letter", "the first frame has the letter");
    second.account.update(cx, OrinAccount::check_at_start);
    second.deliver(cx);
    assert_eq!(second.face(cx), "picture", "from the cache folder");
    second.settle(cx);
    assert_eq!(
        service.routes()[before..],
        ["GET /v1/account", "GET /v1/preferences"],
        "only the start-up check and the preferences asked the service"
    );
}

#[gpui::test]
fn component_signing_out_forgets_the_picture_here_and_in_the_cache(cx: &mut TestAppContext) {
    let (service, folder) = (FakeService::start(), tempfile::tempdir().unwrap());
    service.add_account("orin_user", PASSWORD);
    service.set_profile("orin_user", Some("Ran"), Some(prepared(folder.path())));
    let store = Arc::new(MemoryStore::default());
    let window = window(
        &service,
        AccountSettings::default(),
        (&store, folder.path()),
        cx,
    );
    window.signed_in(cx);
    assert!(folder.path().join("picture-1.png").is_file());
    window
        .account
        .update(cx, |account, cx| account.start(Job::SignOut, cx));
    window.deliver(cx);
    assert_eq!(window.face(cx), "signed_out");
    assert_eq!(window.kept(cx), AccountSettings::default());
    assert!(!folder.path().join("picture-1.png").exists());
}

mod changes;
mod sync;
