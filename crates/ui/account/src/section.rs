/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 23:28:00.822381
+ Revised: 	2026/12/02 16:35:26.369415
*/

//! Settings › Accounts' "Orin account" section, above the agents', its card edited in place with
//! no dialog: while signed out, one row offering Sign in and Create account, which opens the form
//! for signing in, creating an account or recovering it; the recovery code after registering or
//! recovering; while signed in, one row per task split by hairlines: the profile (picture, display
//! name and Sign out), the sync, the devices, the password, and the deletions. While a request runs
//! the card says so, its buttons are disabled, and Esc cancels.

mod code;
mod fields;
mod frame;
mod signed_in;
mod signed_out;
#[cfg(all(test, feature = "test-support"))]
mod tests;
mod working;

pub use fields::Fields;

use crate::{
    actions::CloseSettings,
    controls::{Availability, Controls, measured},
    orin_account::OrinAccount,
    shared::{Shared, SharedAccess},
    theme,
};
use gpui::{AnyElement, App, Context, Entity, FocusHandle, Window, prelude::*};
use orin_account::Phase;

/// What the signed-out card asks for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    /// The card closed to one row: Sign in and Create account, which open the form. It is what a
    /// run without an account shows, and what signing out comes back to.
    #[default]
    Offer,
    SignIn,
    Create,
    /// "Forgot password?": the recovery code and a new password.
    Recover,
}

/// What the signed-in card has open below the account.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Panel {
    #[default]
    None,
    ChangePassword,
    /// Delete account: the password, and what deleting takes with it.
    Delete,
}

pub struct OrinAccountSection {
    account: Entity<OrinAccount>,
    shared: Entity<Shared>,
    controls: Controls,
    pub fields: Fields,
    pub mode: Mode,
    pub panel: Panel,
    /// The card itself, which holds the keyboard while a request runs so Esc reaches it.
    focus: FocusHandle,
    /// A request just started: the card takes the keyboard at its next frame.
    take_keyboard: bool,
    /// The phase the card last saw: only a change of phase clears fields and closes panels, not
    /// a notice dismissed by opening one.
    seen: Phase,
    /// The display name last put in its field, so the field follows the account's only while it
    /// isn't being edited.
    name_shown: Option<String>,
    /// Saves the display name when its field loses the keyboard; made at the first frame, which
    /// has the window it needs.
    name_blur: Option<gpui::Subscription>,
}

impl SharedAccess for OrinAccountSection {
    fn shared(&self) -> &Entity<Shared> {
        &self.shared
    }
}

impl OrinAccountSection {
    pub fn new(account: Entity<OrinAccount>, controls: Controls, cx: &mut Context<Self>) -> Self {
        cx.observe(&account, |section, _, cx| section.account_changed(cx))
            .detach();
        let shared = account.read(cx).shared().clone();
        cx.observe(&shared, |_, _, cx| cx.notify()).detach();
        let fields = Fields::new(&controls, cx);
        fields.connect(cx);
        let seen = account.read(cx).flow().phase();
        Self {
            fields,
            account,
            shared,
            controls,
            mode: Mode::default(),
            panel: Panel::default(),
            focus: cx.focus_handle(),
            take_keyboard: false,
            seen,
            name_shown: None,
            name_blur: None,
        }
    }

    pub fn account<'a>(&self, cx: &'a App) -> &'a OrinAccount {
        self.account.read(cx)
    }

    fn phase(&self, cx: &App) -> Phase {
        self.account(cx).flow().phase()
    }

    /// Whether the card's buttons respond: not while a request runs or Orin quits.
    fn idle(&self, cx: &App) -> bool {
        !matches!(self.phase(cx), Phase::Working(_)) && !self.closing(cx)
    }

    /// Run `job`; the keyboard goes to the card while it runs, so Esc cancels.
    fn start(&mut self, job: orin_account::Job, window: &mut Window, cx: &mut Context<Self>) {
        let started = self
            .account
            .update(cx, |account, cx| account.start(job, cx));
        if started {
            window.focus(&self.focus);
        }
    }

    /// A finished request clears what it used, and closes the panel it came from.
    fn account_changed(&mut self, cx: &mut Context<Self>) {
        let phase = self.phase(cx);
        if std::mem::replace(&mut self.seen, phase) == phase {
            cx.notify();
            return;
        }
        match phase {
            Phase::SignedIn | Phase::RecoveryCode => {
                self.fields.clear_secrets(cx);
                // Signing out later comes back to the closed card, not the form used now.
                self.mode = Mode::Offer;
                if self.account(cx).flow().notice().is_none() {
                    self.panel = Panel::None;
                }
            }
            Phase::SignedOut => self.panel = Panel::None,
            Phase::Working(_) => self.take_keyboard = true,
            Phase::Unreachable => {}
        }
        cx.notify();
    }

    /// Esc while a request runs cancels it, and in the display name puts the saved one back;
    /// otherwise it closes the page as usual.
    fn escape(&mut self, _: &CloseSettings, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(self.phase(cx), Phase::Working(_)) {
            self.account.update(cx, OrinAccount::cancel);
        } else if self.editing_name(window, cx) {
            self.put_name_back(cx);
        } else {
            cx.propagate();
        }
    }

    /// The card's rows in the account's state.
    fn body(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        match self.phase(cx) {
            Phase::SignedOut => vec![self.signed_out(window, cx)],
            Phase::Working(call) => {
                // The form that had the keyboard is gone: the card takes it, so Esc cancels.
                if std::mem::take(&mut self.take_keyboard) {
                    window.focus(&self.focus);
                }
                vec![self.working(call, cx)]
            }
            Phase::RecoveryCode => vec![self.recovery_code(cx)],
            Phase::SignedIn => self.signed_in(window, cx),
            Phase::Unreachable => vec![self.unreachable(cx)],
        }
    }
}

impl Render for OrinAccountSection {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = self.body(window, cx);
        let card = frame::card()
            .track_focus(&self.focus)
            .key_context("OrinAccount")
            .on_action(cx.listener(Self::escape))
            .child(measured(frame::CARD, Availability::Enabled, &self.controls))
            .children(frame::rows(body))
            .children(frame::notice(self.account(cx)));
        theme::column()
            .w_full()
            .gap_3()
            .child(frame::heading())
            .child(card)
    }
}
