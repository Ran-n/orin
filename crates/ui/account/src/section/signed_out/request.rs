/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 23:45:17.766211
+ Revised: 	2026/12/02 16:35:26.643610
*/

//! What the signed-out form asks of the service: the request its fields make once they meet the
//! service's rules, sent by the primary button or by Enter in a field.

use super::super::{
    Mode, OrinAccountSection,
    fields::{secret, text},
};
use gpui::{App, Context, Window};
use orin_account::{
    Job, Secret,
    rules::{password_problem, recovery_code_problem, username_problem},
    wire::{Credentials, Recovery},
};

impl OrinAccountSection {
    /// The request the fields make, once they meet the service's rules.
    pub(in crate::section) fn job(&self, cx: &App) -> Option<Job> {
        let fields = &self.fields;
        let username = text(&fields.username, cx).to_lowercase();
        let device_name = self.account(cx).device_name().to_owned();
        match self.mode {
            Mode::Create => {
                let password = secret(&fields.password, cx);
                let valid = username_problem(&username).is_none()
                    && password_problem(&password, &username).is_none();
                valid.then(|| Job::Register(credentials(username, password, device_name)))
            }
            Mode::SignIn => {
                let password = secret(&fields.password, cx);
                let valid = !username.is_empty() && !password.is_empty();
                valid.then(|| Job::SignIn(credentials(username, password, device_name)))
            }
            Mode::Recover => self.recovery_job(username, device_name, cx),
            Mode::Offer => None,
        }
    }

    fn recovery_job(&self, username: String, device_name: String, cx: &App) -> Option<Job> {
        let code = secret(&self.fields.code, cx);
        let new_password = secret(&self.fields.new_password, cx);
        let valid = !username.is_empty()
            && recovery_code_problem(&code).is_none()
            && password_problem(&new_password, &username).is_none();
        valid.then(|| {
            Job::Recover(Recovery {
                username,
                recovery_code: Secret::new(code),
                new_password: Secret::new(new_password),
                device_name,
            })
        })
    }

    /// Enter in a field: the form's primary action, while signed out. The field keeps the
    /// keyboard, so Esc still reaches the card.
    pub(in crate::section) fn submit_from_field(&mut self, cx: &mut Context<Self>) {
        let signed_out = self.phase(cx) == orin_account::Phase::SignedOut;
        if let Some(job) = self.job(cx).filter(|_| signed_out) {
            self.account
                .update(cx, |account, cx| account.start(job, cx));
        }
    }

    /// The primary button.
    pub(in crate::section) fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(job) = self.job(cx) {
            self.start(job, window, cx);
        }
    }
}

fn credentials(username: String, password: String, device_name: String) -> Credentials {
    Credentials {
        username,
        password: Secret::new(password),
        device_name,
    }
}
