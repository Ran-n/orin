/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 23:28:01.215851
+ Revised: 	2026/12/02 16:35:26.537336
*/

//! The panels the signed-in card opens in place: a new password, and deleting the account.

use super::super::{OrinAccountSection, fields::secret, frame::small};
use crate::{controls::Emphasis, theme};
use gpui::{Context, Div, Window, prelude::*};
use orin_account::{
    Job, Secret,
    rules::{entered_problem, password_problem},
    wire::PasswordChange,
};

// A password that is only being checked has no hint: "Enter the password" would repeat its label.

const DELETES: &str = "Deleting the account deletes it on the account service, with its sign-ins \
    on every device. Orin's settings on this computer stay as they are. It can't be undone.";
impl OrinAccountSection {
    pub(super) fn password_panel(&self, cx: &Context<Self>) -> Div {
        let fields = &self.fields;
        let username = self.account(cx).flow().username().unwrap_or_default();
        let (current, new) = (
            secret(&fields.current_password, cx),
            secret(&fields.new_password, cx),
        );
        let ready =
            entered_problem(&current).is_none() && password_problem(&new, username).is_none();
        let save = self
            .button("orin-account-save-password", cx)
            .emphasis(Emphasis::Primary)
            .single_press()
            .enabled(self.idle(cx) && ready)
            .text("Change password", |view, window, cx| {
                view.change_password(window, cx)
            });
        theme::column()
            .gap_2()
            .child(self.secret_field(("Current password", None), &fields.current_password, cx))
            .child(self.secret_field(
                ("New password", password_problem(&new, username)),
                &fields.new_password,
                cx,
            ))
            .child(theme::row().child(save))
    }

    fn change_password(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let change = PasswordChange {
            current_password: Secret::new(secret(&self.fields.current_password, cx)),
            new_password: Secret::new(secret(&self.fields.new_password, cx)),
        };
        self.start(Job::ChangePassword(change), window, cx);
    }

    pub(super) fn delete_panel(&self, cx: &Context<Self>) -> Div {
        let colors = theme::colors();
        let password = secret(&self.fields.delete_password, cx);
        let delete = self
            .button("orin-account-delete-confirm", cx)
            .emphasis(Emphasis::Danger)
            .single_press()
            .enabled(self.idle(cx) && !password.is_empty())
            .text("Delete account", |view, window, cx| {
                let password = Secret::new(secret(&view.fields.delete_password, cx));
                view.start(Job::DeleteAccount(password), window, cx);
            });
        theme::column()
            .gap_2()
            .child(small(DELETES, colors.error))
            .child(self.secret_field(("Password", None), &self.fields.delete_password, cx))
            .child(theme::row().child(delete))
    }
}
