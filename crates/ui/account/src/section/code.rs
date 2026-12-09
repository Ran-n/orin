/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 23:28:00.884884
+ Revised: 	2026/12/02 16:35:26.399262
*/

//! After registering or recovering: the recovery code, with Copy and "I saved it". It stays until
//! that is pressed, also after leaving the page and coming back in this run, and is never written
//! to disk.

use super::{OrinAccountSection, frame::small};
use crate::{
    assets::Icon,
    controls::{ControlSpec, Emphasis},
    orin_account::OrinAccount,
    theme,
};
use gpui::{AnyElement, ClipboardItem, Context, div, prelude::*, rgb};

const KEEP_IT: &str = "Keep this recovery code somewhere safe, such as a password manager. It is the \
    only way back in if you forget the password: losing both loses the account. Orin shows it once.";

impl OrinAccountSection {
    pub(super) fn recovery_code(&self, cx: &Context<Self>) -> AnyElement {
        let colors = theme::colors();
        let code = self
            .account(cx)
            .flow()
            .code()
            .map(|code| code.expose().to_owned())
            .unwrap_or_default();
        let shown = div()
            .id("orin-account-recovery-code")
            .px_3()
            .py_2()
            .rounded_sm()
            .bg(rgb(colors.background))
            .border_1()
            .border_color(rgb(colors.border))
            .font_family(theme::code_font())
            .text_color(rgb(colors.text))
            .child(code.clone());
        let copy = ControlSpec::new("orin-account-copy-code", &self.controls, cx)
            .tooltip("Copy the recovery code")
            .icon_text(Icon::Copy, "Copy", move |_, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(code.clone()));
            });
        let saved = ControlSpec::new("orin-account-saved-code", &self.controls, cx)
            .emphasis(Emphasis::Primary)
            .large()
            .single_press()
            .text("I saved it", |view, _, cx| {
                view.account.update(cx, OrinAccount::saved_code)
            });
        theme::column()
            .gap_3()
            .child(small(KEEP_IT, colors.soft_text))
            .child(theme::row().gap_2().child(shown).child(copy))
            .child(theme::row().child(saved))
            .into_any_element()
    }
}
