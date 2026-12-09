/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 23:45:17.826050
+ Revised: 	2026/12/02 16:35:26.700141
*/

//! The signed-out card's layout, read from where its controls are drawn: the closed card is one
//! line with its buttons at the right; the open form's two modes sit side by side as one control
//! with Not now at the far right; and the submit button is as wide as its label, with the link
//! beside it rather than under it.

use super::{Mode, card};
use crate::section::frame::CARD;
use gpui::TestAppContext;

/// The vertical middle of a control.
fn middle(bounds: &crate::controls::ControlBounds) -> f32 {
    bounds.y + bounds.height / 2.
}

#[gpui::test]
fn component_the_closed_card_is_one_line_with_its_buttons_at_the_right(cx: &mut TestAppContext) {
    let card = card(cx);
    let frame = card.bounds(CARD);
    let (sign_in, create) = (
        card.bounds("orin-account-mode-sign-in"),
        card.bounds("orin-account-mode-create"),
    );
    assert!((sign_in.y - create.y).abs() < 1., "on one line");
    assert!(
        sign_in.x > frame.x + frame.width / 2.,
        "past the sentence, at the right"
    );
}

#[gpui::test]
fn component_the_form_s_modes_are_one_control_with_not_now_at_the_right(cx: &mut TestAppContext) {
    let mut card = card(cx);
    card.set_mode(Mode::SignIn);
    let (sign_in, create, not_now) = (
        card.bounds("orin-account-mode-sign-in"),
        card.bounds("orin-account-mode-create"),
        card.bounds("orin-account-not-now"),
    );
    let between = create.x - (sign_in.x + sign_in.width);
    assert!(between <= 3., "the two parts touch: {between} px apart");
    let frame = card.bounds(CARD);
    let right = frame.x + frame.width - (not_now.x + not_now.width);
    assert!(
        right <= 18.,
        "Not now ends at the card's padding: {right} px"
    );
}

#[gpui::test]
fn component_the_submit_button_fits_its_label_with_the_link_beside_it(cx: &mut TestAppContext) {
    for (mode, submit, link) in [
        (Mode::SignIn, "orin-account-sign-in", "orin-account-forgot"),
        (Mode::Recover, "orin-account-recover", "orin-account-back"),
    ] {
        let mut card = card(cx);
        card.set_mode(mode);
        let (button, beside, frame) = (card.bounds(submit), card.bounds(link), card.bounds(CARD));
        assert!(button.width < frame.width / 2., "{submit} is no bar");
        assert!(beside.x > button.x + button.width, "{link} is to its right");
        assert!(
            (middle(&button) - middle(&beside)).abs() < 1.,
            "{link} is on its line"
        );
    }
}
