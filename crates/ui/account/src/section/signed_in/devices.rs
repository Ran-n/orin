/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 23:28:01.150448
+ Revised: 	2026/12/02 16:35:26.508923
*/

//! The devices row: "Signed-in devices" with "Sign out other devices" at its right end (greyed,
//! saying why, while this is the only one), and the devices under them, this one marked.

use super::{super::OrinAccountSection, small, title_row};
use crate::theme;
use gpui::{Context, Div, div, prelude::*, rgb};
use orin_account::{Job, wire::Session};

impl OrinAccountSection {
    pub(super) fn devices(&self, cx: &Context<Self>) -> Div {
        let colors = theme::colors();
        let sessions = self.account(cx).flow().sessions();
        let others =
            sessions.is_some_and(|sessions| sessions.iter().any(|session| !session.current));
        let list: Vec<Div> = match sessions {
            None => vec![small(
                "The devices are listed once Orin asks the service.",
                colors.muted,
            )],
            Some(sessions) => sessions.iter().map(device_row).collect(),
        };
        let sign_out_others = self
            .button("orin-account-sign-out-others", cx)
            .enabled(self.idle(cx) && others)
            .tooltip(if others {
                "Sign this account out on every other device"
            } else {
                "No other device is signed in"
            })
            .single_press()
            .text("Sign out other devices", |view, window, cx| {
                view.start(Job::SignOutOthers, window, cx)
            });
        theme::column()
            .gap_2()
            .child(title_row("Signed-in devices", sign_out_others))
            .child(theme::column().gap_1().children(list))
    }
}

/// A device: a dot (the accent for this one), its name, and "(this computer)" after this one's.
fn device_row(session: &Session) -> Div {
    let colors = theme::colors();
    let dot = if session.current {
        colors.accent
    } else {
        colors.faint
    };
    theme::row()
        .gap_2()
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .child(
            div()
                .size(theme::scaled(7.))
                .rounded_full()
                .flex_shrink_0()
                .bg(rgb(dot)),
        )
        .child(
            theme::row()
                .min_w_0()
                .gap_1()
                .child(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_color(rgb(colors.soft_text))
                        .child(session.device_name.clone()),
                )
                .children(session.current.then(|| {
                    div()
                        .flex_shrink_0()
                        .whitespace_nowrap()
                        .text_color(rgb(colors.muted))
                        .child("(this computer)")
                })),
        )
}
