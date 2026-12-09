/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 23:45:17.796903
+ Revised: 	2026/12/02 16:35:26.753955
*/

//! The signed-in card's rows, read from where their controls are drawn: the profile first with
//! nothing above it (no "Signed in as" line), then sync, devices, password and the deletions, one
//! row each; Sign out in the profile row; both deletions on the last row; and "Sign out other
//! devices" greyed while this is the only device.

use super::profile::signed_in;
use crate::section::{Panel, frame::CARD};

use gpui::TestAppContext;

#[gpui::test]
fn component_the_signed_in_card_has_one_row_per_task_in_order(cx: &mut TestAppContext) {
    let card = signed_in(cx);
    let order = [
        "orin-account-avatar",
        "orin-account-sync",
        "orin-account-sign-out-others",
        "orin-account-change-password",
        "orin-account-sync-delete",
    ];
    let tops: Vec<f32> = order.iter().map(|id| card.bounds(id).y).collect();
    for (pair, ids) in tops.windows(2).zip(order.windows(2)) {
        assert!(pair[0] < pair[1], "{} comes before {}", ids[0], ids[1]);
    }
}

#[gpui::test]
fn component_the_profile_opens_the_card_with_no_signed_in_as_line_above_it(
    cx: &mut TestAppContext,
) {
    let card = signed_in(cx);
    let (frame, avatar) = (card.bounds(CARD), card.bounds("orin-account-avatar"));
    // The row's own padding (16) and the card's border (1) are all that is above the avatar.
    let above = avatar.y - frame.y;
    assert!(above <= 17.5, "{above} px above the profile");
}

#[gpui::test]
fn component_sign_out_sits_at_the_right_end_of_the_profile_row(cx: &mut TestAppContext) {
    let card = signed_in(cx);
    let sign_out = card.bounds("orin-account-sign-out");
    let avatar = card.bounds("orin-account-avatar");
    let name = card.bounds("orin-account-display-name");
    assert!(
        (sign_out.y - avatar.y).abs() < 1.,
        "Sign out is top-aligned with the avatar"
    );
    assert!(
        sign_out.x > name.x + name.width,
        "Sign out is right of the display name"
    );
}

#[gpui::test]
fn component_both_deletions_share_the_last_row(cx: &mut TestAppContext) {
    let card = signed_in(cx);
    let synced = card.bounds("orin-account-sync-delete");
    let account = card.bounds("orin-account-delete");
    assert!((synced.y - account.y).abs() < 1., "on one line");
    assert!(synced.x < account.x, "Delete synced preferences first");
    let sync = card.bounds("orin-account-sync");
    assert!(synced.y > sync.y, "not beside the Sync checkbox any more");
}

#[gpui::test]
fn component_sign_out_other_devices_is_greyed_with_only_this_device(cx: &mut TestAppContext) {
    let card = signed_in(cx);
    assert_eq!(card.enabled("orin-account-sign-out-others"), Some(false));
    assert_eq!(card.enabled("orin-account-sign-out"), Some(true));
    let others = card.bounds("orin-account-sign-out-others");
    let frame = card.bounds(CARD);
    assert!(
        others.width < frame.width / 2.,
        "a button as wide as its label, not a bar across the card"
    );
}

#[gpui::test]
fn component_delete_account_opens_its_confirmation_under_the_last_row(cx: &mut TestAppContext) {
    let card = signed_in(cx);
    card.section
        .update(card.cx, |section, cx| section.open(Panel::Delete, cx));
    card.cx.run_until_parked();
    let confirm = card.bounds("orin-account-delete-confirm");
    let delete = card.bounds("orin-account-delete");
    assert!(confirm.y > delete.y, "the confirmation opens under the row");
    assert_eq!(
        card.enabled("orin-account-delete-confirm"),
        Some(false),
        "until the password is typed"
    );
}
