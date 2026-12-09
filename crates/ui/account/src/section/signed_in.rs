/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 23:28:01.081863
+ Revised: 	2026/12/02 16:35:26.482423
*/

//! Signed in: the card's rows, each with one job and split by hairlines: the profile with Sign
//! out, Sync preferences, the signed-in devices, the password, and the deletions (Delete synced
//! preferences, and Delete account…, which asks for the password in place, in the danger colour,
//! and says what is deleted). And signed in but unreachable: the sentence, Try again and Sign out.

mod devices;
mod panels;
mod profile;
mod sync;

use super::{
    OrinAccountSection, Panel,
    frame::{row_title, small},
};
use crate::{
    controls::{ControlSpec, Emphasis},
    theme,
};
use gpui::{AnyElement, Context, Div, Window, prelude::*, px};
use orin_account::{Job, Keeping};

const THIS_RUN: &str = "The system's credential store isn't available, so this sign-in lasts until \
    Orin quits.";
/// A row's name keeps at least this much room before its button goes under it.
const TITLE_ROOM: f32 = 160.0;

impl OrinAccountSection {
    /// The card's rows while signed in, a warning first when the sign-in lasts only this run.
    pub(super) fn signed_in(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let kept_for_run = self.account(cx).flow().keeping() == Keeping::ThisRun;
        let warning = small(THIS_RUN, theme::colors().warning).into_any_element();
        let mut rows: Vec<AnyElement> = kept_for_run.then_some(warning).into_iter().collect();
        rows.push(self.profile_row(window, cx).into_any_element());
        rows.extend([
            self.sync_row(cx).into_any_element(),
            self.devices(cx).into_any_element(),
            self.password_row(cx).into_any_element(),
            self.danger_row(cx).into_any_element(),
        ]);
        rows
    }

    pub(super) fn unreachable(&self, cx: &Context<Self>) -> AnyElement {
        let username = self.account(cx).flow().username().unwrap_or_default();
        let retry = self
            .button("orin-account-retry", cx)
            .text("Try again", |view, window, cx| {
                view.start(Job::Check, window, cx)
            });
        theme::column()
            .gap_3()
            .child(small(unreachable(username), theme::colors().soft_text))
            .child(
                theme::row()
                    .gap_2()
                    .child(retry)
                    .child(self.sign_out_button(cx)),
            )
            .into_any_element()
    }

    /// A control of the card, enabled while nothing runs.
    pub(super) fn button<'a, 'b>(
        &'a self,
        id: &str,
        cx: &'a Context<'b, Self>,
    ) -> ControlSpec<'a, 'b, Self> {
        ControlSpec::new(id, &self.controls, cx).enabled(self.idle(cx))
    }

    fn sign_out_button(&self, cx: &Context<Self>) -> AnyElement {
        self.button("orin-account-sign-out", cx)
            .single_press()
            .text("Sign out", |view, window, cx| {
                view.start(Job::SignOut, window, cx)
            })
    }

    /// "Password" with Change password at its right end, and the form for a new one under them
    /// while it is open.
    fn password_row(&self, cx: &Context<Self>) -> Div {
        let change = self
            .button("orin-account-change-password", cx)
            .emphasis(self.opens(Panel::ChangePassword, Emphasis::Normal))
            .text("Change password", |view, _, cx| {
                view.open(Panel::ChangePassword, cx)
            });
        theme::column()
            .gap_3()
            .child(title_row("Password", change))
            .children((self.panel == Panel::ChangePassword).then(|| self.password_panel(cx)))
    }

    /// Delete synced preferences and Delete account…, in the danger colour; deleting the account
    /// asks for the password under them.
    fn danger_row(&self, cx: &Context<Self>) -> Div {
        let delete_synced = self
            .button("orin-account-sync-delete", cx)
            .emphasis(Emphasis::Destructive)
            .single_press()
            .text("Delete synced preferences", |view, _, cx| {
                view.account
                    .update(cx, crate::orin_account::OrinAccount::delete_synced)
            });
        let delete = self
            .button("orin-account-delete", cx)
            .emphasis(self.opens(Panel::Delete, Emphasis::Destructive))
            .text("Delete account…", |view, _, cx| {
                view.open(Panel::Delete, cx)
            });
        theme::column()
            .gap_3()
            .child(
                theme::row()
                    .flex_wrap()
                    .gap_2()
                    .child(delete_synced)
                    .child(delete),
            )
            .children((self.panel == Panel::Delete).then(|| self.delete_panel(cx)))
    }

    pub(super) fn open(&mut self, panel: Panel, cx: &mut Context<Self>) {
        self.panel = if self.panel == panel {
            Panel::None
        } else {
            panel
        };
        self.account.update(cx, |account, cx| account.dismiss(cx));
        cx.notify();
    }

    /// The emphasis of the button that opens `panel`: selected while it is open, `closed`
    /// otherwise.
    fn opens(&self, panel: Panel, closed: Emphasis) -> Emphasis {
        if self.panel == panel {
            Emphasis::Selected
        } else {
            closed
        }
    }
}

/// What the card says while the service can't be reached.
fn unreachable(username: &str) -> String {
    format!(
        "Orin's account service can't be reached, so @{username} isn't checked. Orin works \
         without it."
    )
}

/// A row's name with `button` at its right end; the button goes under the name when the row is
/// too narrow for both.
fn title_row(title: &'static str, button: AnyElement) -> Div {
    theme::row()
        .flex_wrap()
        .gap_2()
        .child(row_title(title).min_w(px(TITLE_ROOM)))
        .child(button)
}
