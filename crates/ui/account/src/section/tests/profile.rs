/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 03:59:36.408386
+ Revised: 	2026/12/02 16:35:26.728418
*/

//! The signed-in card's profile: the avatar and its buttons, and the display name edited in place:
//! Enter saves, leaving the field saves, Esc puts the saved name back, and an unchanged name sends
//! nothing.

use super::{Card, Mode, PASSWORD, card};
use crate::{actions::CloseSettings, section::fields::text};
use gpui::TestAppContext;
use orin_account::Phase;

/// The card signed in to `orin_user`, its devices listed.
pub(super) fn signed_in(cx: &mut TestAppContext) -> Card<'_> {
    let mut card = card(cx);
    // A test window is inactive until told otherwise, and an inactive window hears no blur.
    card.cx.update(|window, _| window.activate_window());
    card.service.add_account("orin_user", PASSWORD);
    card.set_mode(Mode::SignIn);
    card.type_into(|fields| &fields.username, "orin_user");
    card.type_into(|fields| &fields.password, PASSWORD);
    card.cx.simulate_keystrokes("enter");
    card.deliver();
    card.deliver();
    assert_eq!(card.phase(), Phase::SignedIn);
    card
}

fn renames(card: &Card<'_>) -> usize {
    card.service
        .routes()
        .iter()
        .filter(|route| *route == "PATCH /v1/account")
        .count()
}

fn shown_in_field(card: &mut Card<'_>) -> String {
    card.section.read_with(card.cx, |section, cx| {
        text(&section.fields.display_name, cx)
    })
}

#[gpui::test]
fn component_the_avatar_and_its_buttons_show_signed_in(cx: &mut TestAppContext) {
    let card = signed_in(cx);
    assert_eq!(card.enabled("orin-account-avatar"), Some(true));
    assert_eq!(card.enabled("orin-account-choose-picture"), Some(true));
    assert_eq!(
        card.enabled("orin-account-remove-picture"),
        Some(false),
        "nothing to remove yet"
    );
    assert_eq!(card.enabled("orin-account-display-name"), Some(true));
}

#[gpui::test]
fn component_enter_saves_the_name_and_esc_puts_the_saved_one_back(cx: &mut TestAppContext) {
    let mut card = signed_in(cx);
    card.type_into(|fields| &fields.display_name, "Ran");
    card.cx.simulate_keystrokes("enter");
    card.deliver_profile();
    assert_eq!(renames(&card), 1);
    assert_eq!(
        card.service.display_name("orin_user").as_deref(),
        Some("Ran")
    );
    card.type_into(|fields| &fields.display_name, " Hash");
    assert_eq!(shown_in_field(&mut card), "Ran Hash");
    card.cx.dispatch_action(CloseSettings);
    card.cx.run_until_parked();
    assert_eq!(
        shown_in_field(&mut card),
        "Ran",
        "Esc put the saved name back"
    );
    assert_eq!(renames(&card), 1, "and sent nothing");
}

#[gpui::test]
fn component_leaving_the_field_saves_and_an_unchanged_name_sends_nothing(cx: &mut TestAppContext) {
    let mut card = signed_in(cx);
    card.type_into(|fields| &fields.display_name, "Ran");
    card.leave_the_field();
    card.deliver_profile();
    assert_eq!(renames(&card), 1, "leaving the field saved it");
    card.type_into(|fields| &fields.display_name, "");
    card.leave_the_field();
    assert_eq!(renames(&card), 1, "an unchanged name sends nothing");
}
