/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 23:28:01.290541
+ Revised: 	2026/12/27 04:09:27.998855
*/

//! Signed out: first one row saying so, with Sign in and Create account at its right end, so the
//! optional account takes little room above the agents'. Either opens the form: the two as a
//! segmented control with "Not now" (which closes the form) at the right, the username and
//! password, and the primary button with "Forgot password?" beside it, the button enabled only once
//! the fields meet the service's rules. "Forgot password?" shows the recovery fields in the same
//! card. A field's hint says only what its label doesn't: the rules while creating an account.

mod request;

use super::{
    Mode, OrinAccountSection,
    fields::{Labelled, secret, text},
};
use crate::{
    controls::{ControlSpec, Emphasis},
    texts::{security, sign_in as texts},
    theme,
};
use gpui::{AnyElement, Context, Div, Window, div, prelude::*, px, rgb};
use orin_account::rules::{password_problem, recovery_code_problem, username_problem};

/// The ids of Sign in and Create account, in the closed card and in the form's switch alike.
const SIGN_IN_TAB: &str = "orin-account-mode-sign-in";
const CREATE_TAB: &str = "orin-account-mode-create";
/// The closed card's sentence keeps at least this much room before its buttons go under it.
const OFFER_ROOM: f32 = 200.0;

impl OrinAccountSection {
    pub(super) fn signed_out(&mut self, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let fields = match self.mode {
            Mode::Offer => return self.offer(cx).into_any_element(),
            Mode::SignIn | Mode::Create => self.credential_fields(cx),
            Mode::Recover => self.recovery_fields(cx),
        };
        theme::column()
            .w_full()
            .gap_3()
            .child(self.mode_switch(cx))
            .children(fields)
            .child(self.primary_row(cx))
            .into_any_element()
    }

    /// The closed card: that no one is signed in, with Sign in and Create account at the right.
    fn offer(&self, cx: &Context<Self>) -> Div {
        let button = |id: &str, label: &'static str, mode: Mode| {
            ControlSpec::new(id, &self.controls, cx)
                .enabled(self.idle(cx))
                .text(label, move |view, _, cx| view.switch(mode, cx))
        };
        let colors = theme::colors();
        theme::row()
            .flex_wrap()
            .gap_2()
            .child(
                div()
                    .flex_1()
                    .min_w(px(OFFER_ROOM))
                    .text_color(rgb(colors.soft_text))
                    .child(texts::not_signed_in()),
            )
            .child(button(SIGN_IN_TAB, texts::sign_in(), Mode::SignIn))
            .child(button(CREATE_TAB, texts::create(), Mode::Create))
    }

    /// Sign in and Create account as one segmented control, the open one filled, and "Not now",
    /// which closes the form, at the right.
    fn mode_switch(&self, cx: &Context<Self>) -> Div {
        let tab = |id: &str, label: &'static str, mode: Mode| {
            let emphasis = if self.mode == mode {
                Emphasis::Selected
            } else {
                Emphasis::Ghost
            };
            ControlSpec::new(id, &self.controls, cx)
                .emphasis(emphasis)
                .enabled(self.idle(cx))
                .text(label, move |view, _, cx| view.switch(mode, cx))
        };
        let close = ControlSpec::new("orin-account-not-now", &self.controls, cx)
            .emphasis(Emphasis::Ghost)
            .enabled(self.idle(cx))
            .text(texts::not_now(), |view, _, cx| view.close_form(cx));
        let colors = theme::colors();
        let segments = theme::row()
            .p(px(2.))
            .gap(px(2.))
            .rounded(theme::scaled(theme::RADIUS + 2.))
            .border_1()
            .border_color(rgb(colors.border))
            .bg(rgb(colors.background))
            .child(tab(SIGN_IN_TAB, texts::sign_in(), Mode::SignIn))
            .child(tab(CREATE_TAB, texts::create(), Mode::Create));
        theme::row()
            .gap_2()
            .child(segments)
            .child(div().flex_1())
            .child(close)
    }

    /// "Not now": back to the one row, the secrets typed so far forgotten.
    pub(super) fn close_form(&mut self, cx: &mut Context<Self>) {
        self.fields.clear_secrets(cx);
        self.switch(Mode::Offer, cx);
    }

    fn credential_fields(&self, cx: &Context<Self>) -> Vec<Div> {
        let fields = &self.fields;
        let username = text(&fields.username, cx);
        let password = secret(&fields.password, cx);
        // Signing in, a hint would only repeat the label; creating, it gives the service's rules.
        let (username_hint, password_hint) = match self.mode {
            Mode::Create => (
                username_problem(&username),
                password_problem(&password, &username),
            ),
            _ => (None, None),
        };
        vec![
            Labelled {
                label: texts::username(),
                field: fields.username.clone(),
                eye: None,
                hint: username_hint,
            }
            .into_element(),
            self.secret_field((security::password(), password_hint), &fields.password, cx),
        ]
    }

    fn recovery_fields(&self, cx: &Context<Self>) -> Vec<Div> {
        let fields = &self.fields;
        let username = text(&fields.username, cx);
        let (code, new_password) = (secret(&fields.code, cx), secret(&fields.new_password, cx));
        vec![
            Labelled {
                label: texts::username(),
                field: fields.username.clone(),
                eye: None,
                hint: None,
            }
            .into_element(),
            self.secret_field(
                (texts::recovery_code(), recovery_code_problem(&code)),
                &fields.code,
                cx,
            ),
            self.secret_field(
                (
                    security::new_password(),
                    password_problem(&new_password, &username),
                ),
                &fields.new_password,
                cx,
            ),
        ]
    }

    /// The primary button, as wide as its label, with the small link beside it.
    fn primary_row(&self, cx: &Context<Self>) -> Div {
        let (id, label) = match self.mode {
            Mode::Offer | Mode::SignIn => ("orin-account-sign-in", texts::sign_in()),
            Mode::Create => ("orin-account-create", texts::create()),
            Mode::Recover => ("orin-account-recover", texts::recover()),
        };
        let primary = ControlSpec::new(id, &self.controls, cx)
            .emphasis(Emphasis::Primary)
            .large()
            .single_press()
            .enabled(self.idle(cx) && self.job(cx).is_some())
            .text(label, |view, window, cx| view.submit(window, cx));
        let (link_id, link, mode) = match self.mode {
            Mode::Recover => ("orin-account-back", texts::back(), Mode::SignIn),
            _ => ("orin-account-forgot", texts::forgot(), Mode::Recover),
        };
        let link = ControlSpec::new(link_id, &self.controls, cx)
            .emphasis(Emphasis::Ghost)
            .enabled(self.idle(cx))
            .text(link, move |view, _, cx| view.switch(mode, cx));
        theme::row().flex_wrap().gap_3().child(primary).child(link)
    }

    fn switch(&mut self, mode: Mode, cx: &mut Context<Self>) {
        self.mode = mode;
        self.account.update(cx, |account, cx| account.dismiss(cx));
        cx.notify();
    }
}
