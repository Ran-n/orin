// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:28:00.680191
//+ Revised: 	2026/11/30 03:59:40.034112
// -----------------------------------------------------------------------------

//! The account in the window, against the stand-in service: a sign-in kept in the settings by
//! name, a cancelled request's late answer dropped, no thread and no request without an account,
//! a sign-in the store can't keep, and the thread stopping at quit without waiting for the network.

use super::{AccountService, OrinAccount};
use crate::{events::Event, shared::Shared};
use gpui::{AppContext, Entity, TestAppContext};
use orin_account::{
    Call, Job, Keeping, Phase, Secret,
    testing::{FakeService, Fault},
    wire::Credentials,
};
use orin_credentials::{
    CredentialStore,
    memory::{Availability, MemoryStore},
};
use orin_settings::{AccountSettings, WorkspaceSettings};
use std::{
    sync::{Arc, mpsc},
    time::{Duration, Instant},
};

const PASSWORD: &str = "correct horse battery";

impl OrinAccount {
    /// An answer from the thread, as the workspace hands it over.
    pub(crate) fn hear(&mut self, event: Event, cx: &mut gpui::Context<Self>) {
        match event {
            Event::OrinAccount {
                generation,
                outcome,
            } => self.answered(generation, outcome, cx),
            Event::OrinProfile {
                generation,
                outcome,
            } => self.profile_answered(generation, outcome, cx),
            Event::OrinSync { generation, answer } => self.sync_answered(generation, answer, cx),
            _ => panic!("another event came"),
        }
    }
}

struct Setup {
    service: FakeService,
    shared: Entity<Shared>,
    account: Entity<OrinAccount>,
    receiver: mpsc::Receiver<Event>,
}

fn setup(
    username: Option<&str>,
    store: Arc<dyn CredentialStore>,
    cx: &mut TestAppContext,
) -> Setup {
    let service = FakeService::start();
    service.add_account("orin_user", PASSWORD);
    let settings = WorkspaceSettings {
        account: AccountSettings {
            username: username.map(str::to_owned),
            ..AccountSettings::default()
        },
        ..WorkspaceSettings::default()
    };
    let shared = cx.new(|_| Shared::new(settings, None));
    let (sender, receiver) = crate::events::channel();
    let parts = AccountService {
        endpoint: service.endpoint(),
        store,
        device_name: "Test computer".into(),
        cache: None,
    };
    let account = cx.new(|cx| OrinAccount::new(shared.clone(), sender, parts, cx));
    Setup {
        service,
        shared,
        account,
        receiver,
    }
}

fn memory() -> Arc<dyn CredentialStore> {
    Arc::new(MemoryStore::default())
}

fn sign_in() -> Job {
    Job::SignIn(Credentials {
        username: "orin_user".into(),
        password: Secret::new(PASSWORD),
        device_name: "Test computer".into(),
    })
}

/// Hand the window the next answer, as the shell does.
fn deliver(setup: &Setup, cx: &mut TestAppContext) {
    let event = setup
        .receiver
        .recv_timeout(Duration::from_secs(10))
        .expect("an answer");
    let Event::OrinAccount {
        generation,
        outcome,
    } = event
    else {
        panic!("another event came");
    };
    setup
        .account
        .update(cx, |account, cx| account.answered(generation, outcome, cx));
}

fn username(setup: &Setup, cx: &mut TestAppContext) -> Option<String> {
    setup
        .shared
        .read_with(cx, |shared, _| shared.settings.account.username.clone())
}

#[gpui::test]
fn component_a_sign_in_is_remembered_by_name(cx: &mut TestAppContext) {
    let setup = setup(None, memory(), cx);
    assert!(
        setup
            .account
            .update(cx, |account, cx| account.start(sign_in(), cx))
    );
    deliver(&setup, cx);
    setup.account.read_with(cx, |account, _| {
        assert_eq!(
            account.flow().phase(),
            Phase::Working(Call::Sessions),
            "the devices are asked for at once"
        );
    });
    assert_eq!(username(&setup, cx).as_deref(), Some("orin_user"));
    deliver(&setup, cx);
    setup.account.read_with(cx, |account, _| {
        assert_eq!(account.flow().phase(), Phase::SignedIn);
        assert_eq!(account.flow().sessions().map(<[_]>::len), Some(1));
    });
}

#[gpui::test]
fn component_a_late_answer_after_cancel_changes_nothing(cx: &mut TestAppContext) {
    let setup = setup(None, memory(), cx);
    setup.account.update(cx, |account, cx| {
        account.start(sign_in(), cx);
        account.cancel(cx);
    });
    deliver(&setup, cx);
    setup.account.read_with(cx, |account, _| {
        assert_eq!(account.flow().phase(), Phase::SignedOut);
    });
    assert_eq!(username(&setup, cx), None);
    assert_eq!(
        setup.service.sessions_of("orin_user"),
        0,
        "the late sign-in was undone"
    );
}

#[gpui::test]
fn component_without_an_account_nothing_starts_and_nothing_is_asked(cx: &mut TestAppContext) {
    let setup = setup(None, memory(), cx);
    setup.account.update(cx, |account, cx| {
        account.check_at_start(cx);
        account.opened(cx);
        assert!(account.take_thread().is_none(), "no thread was started");
    });
    assert_eq!(setup.service.requests(), 0);
}

#[gpui::test]
fn component_a_remembered_name_without_a_saved_sign_in_signs_out(cx: &mut TestAppContext) {
    let setup = setup(Some("orin_user"), memory(), cx);
    setup.account.read_with(cx, |account, _| {
        assert_eq!(
            account.flow().phase(),
            Phase::SignedIn,
            "the first frame names it"
        );
    });
    setup.account.update(cx, OrinAccount::check_at_start);
    deliver(&setup, cx);
    setup.account.read_with(cx, |account, _| {
        assert_eq!(account.flow().phase(), Phase::SignedOut);
    });
    assert_eq!(username(&setup, cx), None);
    assert_eq!(
        setup.service.requests(),
        0,
        "without a token nothing is sent"
    );
}

#[gpui::test]
fn component_a_sign_in_the_store_can_t_keep_lasts_for_this_run(cx: &mut TestAppContext) {
    let unavailable: Arc<dyn CredentialStore> =
        Arc::new(MemoryStore::new(Availability::Unavailable));
    let setup = setup(None, unavailable, cx);
    setup
        .account
        .update(cx, |account, cx| account.start(sign_in(), cx));
    deliver(&setup, cx);
    setup.account.read_with(cx, |account, _| {
        assert!(account.flow().signed_in());
        assert_eq!(account.flow().keeping(), Keeping::ThisRun);
    });
    assert_eq!(username(&setup, cx), None, "the next start is signed out");
}

#[gpui::test]
fn shutdown_the_thread_stops_at_once_even_while_a_request_hangs(cx: &mut TestAppContext) {
    let setup = setup(None, memory(), cx);
    setup.service.fail("POST /v1/sessions", Fault::Hang);
    setup
        .account
        .update(cx, |account, cx| account.start(sign_in(), cx));
    std::thread::sleep(Duration::from_millis(200));
    let thread = setup
        .account
        .update(cx, |account, _| account.take_thread())
        .unwrap();
    let started = Instant::now();
    thread.stop(None);
    assert!(
        started.elapsed() < Duration::from_millis(500),
        "quitting waited for the network"
    );
}

#[gpui::test]
fn shutdown_an_idle_thread_is_joined(cx: &mut TestAppContext) {
    let setup = setup(None, memory(), cx);
    setup
        .account
        .update(cx, |account, cx| account.start(sign_in(), cx));
    deliver(&setup, cx);
    let thread = setup
        .account
        .update(cx, |account, _| account.take_thread())
        .unwrap();
    let started = Instant::now();
    thread.stop(None);
    assert!(started.elapsed() < Duration::from_secs(1));
}

#[gpui::test]
fn component_nothing_starts_once_orin_quits(cx: &mut TestAppContext) {
    let setup = setup(None, memory(), cx);
    setup.shared.update(cx, |shared, _| shared.closing = true);
    assert!(
        !setup
            .account
            .update(cx, |account, cx| account.start(sign_in(), cx))
    );
    assert_eq!(setup.service.requests(), 0);
}

mod profile;
