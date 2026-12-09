/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 23:28:01.431422
+ Revised: 	2026/12/02 16:35:26.779556
*/

//! While a request runs: what it is doing, and Cancel (or Esc).

use super::{OrinAccountSection, frame::small};
use crate::{
    assets::Icon,
    controls::{ControlSpec, icon},
    orin_account::OrinAccount,
    shared::SharedAccess,
    theme,
};
use gpui::{AnyElement, Context, prelude::*};
use orin_account::Call;

impl OrinAccountSection {
    pub(super) fn working(&self, call: Call, cx: &Context<Self>) -> AnyElement {
        let colors = theme::colors();
        let cancel = ControlSpec::new("orin-account-cancel", &self.controls, cx)
            .tooltip("Stop waiting for the account service (Esc)")
            .single_press()
            .enabled(!self.closing(cx))
            .text("Cancel", |view, _, cx| {
                view.account.update(cx, OrinAccount::cancel)
            });
        theme::column()
            .gap_3()
            .child(
                theme::row()
                    .gap_2()
                    .child(icon(Icon::Working, colors.walnut))
                    .child(small(doing(call), colors.text)),
            )
            .child(theme::row().child(cancel))
            .into_any_element()
    }
}

/// What the card says while `call` runs.
pub fn doing(call: Call) -> &'static str {
    match call {
        Call::Register => "Creating the account…",
        Call::SignIn => "Signing in…",
        Call::Recover => "Recovering the account…",
        Call::SignOut => "Signing out…",
        Call::SignOutOthers => "Signing out the other devices…",
        Call::Sessions => "Listing the signed-in devices…",
        Call::ChangePassword => "Changing the password…",
        Call::DeleteAccount => "Deleting the account…",
        Call::Check => "Checking the sign-in…",
    }
}
