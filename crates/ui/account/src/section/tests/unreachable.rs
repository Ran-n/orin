// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 04:53:37.296551
//+ Revised: 	2026/11/30 04:53:37.296551
// -----------------------------------------------------------------------------

//! Signed in, with the service out of reach: the card says so once, in its body, and not again
//! in the notice under it.

use super::super::frame;
use crate::{
    events::Event,
    orin_account::{AccountService, OrinAccount},
    shared::Shared,
};
use gpui::{AppContext, Entity, TestAppContext};
use orin_account::{
    AccountError, Notice, Phase,
    endpoint::{Build, Endpoint},
    worker::TOKEN_KEY,
};
use orin_credentials::{CredentialStore, memory::MemoryStore};
use orin_settings::{AccountSettings, WorkspaceSettings};
use std::{
    net::TcpListener,
    sync::{Arc, mpsc::Receiver},
    time::Duration,
};

/// A service address nothing listens on.
fn nowhere() -> Endpoint {
    let port = TcpListener::bind("127.0.0.1:0")
        .and_then(|listener| listener.local_addr())
        .expect("a free port")
        .port();
    Endpoint::for_driver(Build::Debug, Some(&format!("http://127.0.0.1:{port}")))
}

/// An account the settings and the store remember, on a service nobody answers for.
fn remembered_nowhere(cx: &mut TestAppContext) -> (Entity<OrinAccount>, Receiver<Event>) {
    let store = Arc::new(MemoryStore::default());
    store.write(TOKEN_KEY, "kept-token").unwrap();
    let settings = WorkspaceSettings {
        account: AccountSettings {
            username: Some("orin_user".into()),
            ..AccountSettings::default()
        },
        ..WorkspaceSettings::default()
    };
    let shared = cx.new(|_| Shared::new(settings, None));
    let (sender, receiver) = crate::events::channel();
    let parts = AccountService {
        endpoint: nowhere(),
        store,
        device_name: "Test computer".into(),
        cache: None,
    };
    let account = cx.new(|cx| OrinAccount::new(shared, sender, parts, cx));
    (account, receiver)
}

#[gpui::test]
fn regression_the_unreachable_card_says_its_sentence_once(cx: &mut TestAppContext) {
    // The body said "can't be reached" and the failed check's notice said it again below it.
    let (account, receiver) = remembered_nowhere(cx);
    account.update(cx, OrinAccount::check_at_start);
    while account.read_with(cx, |account, _| {
        account.flow().phase() != Phase::Unreachable
    }) {
        let event: Event = receiver
            .recv_timeout(Duration::from_secs(10))
            .expect("an answer");
        account.update(cx, |account, cx| account.hear(event, cx));
        cx.run_until_parked();
    }
    account.read_with(cx, |account, _| {
        let notice = account.flow().notice().expect("the failed check is kept");
        assert!(matches!(
            notice,
            Notice::Failed {
                error: AccountError::Unreachable(_),
                ..
            }
        ));
        assert!(frame::said_by_the_body(Phase::Unreachable, notice));
        assert!(frame::notice(account).is_none(), "said twice");
    });
    // Another failure while signed in is still said under the card.
    let other = Notice::Failed {
        call: orin_account::Call::Check,
        error: AccountError::Unreadable,
    };
    assert!(!frame::said_by_the_body(Phase::Unreachable, &other));
}
