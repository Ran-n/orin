// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:36.487131
//+ Revised: 	2026/11/30 03:59:36.487131
// -----------------------------------------------------------------------------

//! The signed-in card's "Sync preferences": the switch and "Delete synced preferences" shown, the
//! notice with "Keep this computer's instead" after the account's preferences were applied, and
//! Retry once a request failed. The card's registry keeps a control once drawn, so what goes
//! away is checked in the account's state.

use super::{Card, Mode, PASSWORD, card};
use crate::{orin_account::OrinAccount, shared::SharedAccess};
use gpui::TestAppContext;
use orin_account::{SyncStatus, testing::Fault};
use serde_json::json;
use std::time::Duration;

/// Hand the card every answer until none comes for a moment.
fn settle(card: &mut Card<'_>) {
    while let Ok(event) = card.receiver.recv_timeout(Duration::from_millis(400)) {
        card.account
            .update(card.cx, |account, cx| account.hear(event, cx));
        card.cx.run_until_parked();
    }
}

fn signed_in(card: &mut Card<'_>) {
    card.set_mode(Mode::SignIn);
    card.type_into(|fields| &fields.username, "orin_user");
    card.type_into(|fields| &fields.password, PASSWORD);
    card.cx.simulate_keystrokes("enter");
    settle(card);
}

fn status(card: &mut Card<'_>) -> SyncStatus {
    card.account
        .read_with(card.cx, |account, _| account.syncer().status().clone())
}

#[gpui::test]
fn component_the_card_shows_the_switch_and_offers_this_computers_preferences(
    cx: &mut TestAppContext,
) {
    let mut card = card(cx);
    card.service.add_account("orin_user", PASSWORD);
    card.service
        .set_preferences("orin_user", json!({"schema": 1, "theme": "light"}));
    signed_in(&mut card);
    assert_eq!(status(&mut card), SyncStatus::Synced);
    assert_eq!(card.enabled("orin-account-sync"), Some(true));
    assert_eq!(card.enabled("orin-account-sync-delete"), Some(true));
    assert_eq!(card.enabled("orin-account-sync-keep"), Some(true));
    assert_eq!(card.enabled("orin-account-sync-retry"), None);
    card.account.update(card.cx, OrinAccount::dismiss_sync);
    card.cx.run_until_parked();
    let kept = card.account.read_with(card.cx, |account, cx| {
        account.syncer().notice(account.settings(cx))
    });
    assert_eq!(kept, None, "dismissed");
}

#[gpui::test]
fn component_a_failed_sync_is_said_with_retry(cx: &mut TestAppContext) {
    let mut card = card(cx);
    card.service.add_account("orin_user", PASSWORD);
    let busy = Fault::Answer {
        status: 503,
        code: "busy",
        retry_after: None,
    };
    card.service.fail("GET /v1/preferences", busy);
    signed_in(&mut card);
    assert!(matches!(status(&mut card), SyncStatus::Failed(_)));
    assert_eq!(card.enabled("orin-account-sync-retry"), Some(true));
    card.service.heal("GET /v1/preferences");
    card.account.update(card.cx, OrinAccount::retry_sync);
    settle(&mut card);
    assert_eq!(status(&mut card), SyncStatus::Synced);
}

#[gpui::test]
fn component_delete_synced_preferences_empties_the_account_and_turns_the_switch_off(
    cx: &mut TestAppContext,
) {
    let mut card = card(cx);
    card.service.add_account("orin_user", PASSWORD);
    signed_in(&mut card);
    assert!(card.service.preferences("orin_user").1.is_some());
    card.account.update(card.cx, OrinAccount::delete_synced);
    settle(&mut card);
    assert_eq!(card.service.preferences("orin_user").1, None);
    assert_eq!(status(&mut card), SyncStatus::Off);
}
