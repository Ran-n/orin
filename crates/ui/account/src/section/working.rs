/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 23:28:01.431422
+ Revised: 	2026/12/27 04:09:28.085896
*/

//! While a request runs: what it is doing, and Cancel (or Esc).

use super::{OrinAccountSection, frame::small};
use crate::{
    assets::Icon,
    controls::{ControlSpec, icon},
    orin_account::OrinAccount,
    shared::SharedAccess,
    texts::card as texts,
    theme,
};
use gpui::{AnyElement, Context, prelude::*};
use orin_account::Call;
use orin_i18n::common;

impl OrinAccountSection {
    pub(super) fn working(&self, call: Call, cx: &Context<Self>) -> AnyElement {
        let colors = theme::colors();
        let cancel = ControlSpec::new("orin-account-cancel", &self.controls, cx)
            .tooltip(texts::stop_waiting())
            .single_press()
            .enabled(!self.closing(cx))
            .text(common::cancel(), |view, _, cx| {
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
        Call::Register => texts::creating(),
        Call::SignIn => texts::signing_in(),
        Call::Recover => texts::recovering(),
        Call::SignOut => texts::signing_out(),
        Call::SignOutOthers => texts::signing_out_others(),
        Call::Sessions => texts::listing_devices(),
        Call::ChangePassword => texts::changing_password(),
        Call::DeleteAccount => texts::deleting(),
        Call::Check => texts::checking(),
    }
}
