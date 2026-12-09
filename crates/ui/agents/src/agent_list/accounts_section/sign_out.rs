/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.472293
+ Revised: 	2026/12/02 16:35:20.472293
*/

//! Settings › Accounts: signing an agent out. A signed-in Claude Code or Codex card offers
//! **Sign out**, which asks in place first (a running session of that agent fails its next
//! request), then closes the page and runs the agent's own sign-out in the terminal, as Sign in
//! does. Gemini CLI has no sign-out command: its card says which file to delete instead.
//!
//! Doesn't own: the command line (`orin-agents` `accounts/sign_in.rs`) or the card
//! (`card.rs`).

use super::{AccountsEvent, AccountsSection};
use crate::{
    agent_list::{AgentList, provider_id},
    controls::{ControlSpec, Emphasis},
    shared::SharedAccess,
    theme,
};
use gpui::{AnyElement, App, Context, div, prelude::*, rgb};
use orin_agents::{
    Provider,
    accounts::{SignIn, sign_out_command_line},
};

/// What a signed-in Gemini CLI card says, since it has no sign-out command.
pub const GEMINI_SIGN_OUT: &str = "To sign out of Gemini CLI, delete ~/.gemini/oauth_creds.json";

impl AccountsSection {
    /// Whether `provider` is signed in, as its last check said.
    fn signed_in(&self, provider: Provider, cx: &App) -> bool {
        let list = self.agent_list.read(cx);
        list.account(provider)
            .is_some_and(|account| matches!(account.sign_in, SignIn::SignedIn(_)))
    }

    /// The card's sign-out part: the button, its question, or Gemini's hint; none while the agent
    /// isn't signed in.
    pub(super) fn sign_out_part(
        &self,
        provider: Provider,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        if !self.signed_in(provider, cx) {
            return None;
        }
        if provider.sign_out_args().is_none() {
            return Some(gemini_hint());
        }
        if self.asking_sign_out == Some(provider) {
            return Some(self.sign_out_question(provider, cx));
        }
        let button = ControlSpec::new(
            format!("account-sign-out-{}", provider_id(provider)),
            &self.controls,
            cx,
        )
        .enabled(self.project_open && !self.closing(cx))
        .tooltip("Sign this agent out, to sign in with another account")
        .text("Sign out", move |view, _, cx| {
            view.ask_sign_out(provider, cx)
        });
        Some(button)
    }

    /// "Sign out of Claude Code? Sign out · Cancel", in place.
    fn sign_out_question(&self, provider: Provider, cx: &Context<Self>) -> AnyElement {
        let id = provider_id(provider);
        let confirm =
            ControlSpec::new(format!("account-sign-out-confirm-{id}"), &self.controls, cx)
                .enabled(self.project_open && !self.closing(cx))
                .emphasis(Emphasis::Primary)
                .text("Sign out", move |view, _, cx| view.sign_out(provider, cx));
        let cancel = ControlSpec::new(format!("account-sign-out-cancel-{id}"), &self.controls, cx)
            .text("Cancel", |view, _, cx| view.cancel_sign_out(cx));
        theme::row()
            .gap_2()
            .child(
                div()
                    .text_size(theme::scaled(theme::SMALL_TEXT))
                    .text_color(rgb(theme::colors().text))
                    .child(format!("Sign out of {}?", provider.label())),
            )
            .child(confirm)
            .child(cancel)
            .into_any_element()
    }

    pub(super) fn ask_sign_out(&mut self, provider: Provider, cx: &mut Context<Self>) {
        self.asking_sign_out = Some(provider);
        cx.notify();
    }

    pub(super) fn cancel_sign_out(&mut self, cx: &mut Context<Self>) {
        self.asking_sign_out = None;
        cx.notify();
    }

    /// Run `provider`'s own sign-out in the terminal; the account is checked again afterwards,
    /// as after a sign-in.
    pub fn sign_out(&mut self, provider: Provider, cx: &mut Context<Self>) {
        self.asking_sign_out = None;
        let cli = self
            .agent_list
            .read(cx)
            .account(provider)
            .and_then(|account| account.cli.clone());
        let Some(cli) = cli.filter(|_| self.project_open && !self.closing(cx)) else {
            cx.notify();
            return;
        };
        let Some(command) = sign_out_command_line(provider, &cli) else {
            tracing::warn!(target: "orin::accounts", provider = provider.label(), "sign-out path can't be typed safely");
            self.fail(
                format!(
                    "The {} command's path contains %, which the terminal would change. \
                     Run its sign-out yourself in the terminal.",
                    provider.cli()
                ),
                cx,
            );
            cx.notify();
            return;
        };
        tracing::info!(target: "orin::accounts", provider = provider.label(), "sign-out started in the terminal");
        self.agent_list.update(cx, AgentList::forget_accounts);
        cx.emit(AccountsEvent::SignIn(format!("{command}\r")));
        cx.notify();
    }
}

fn gemini_hint() -> AnyElement {
    div()
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(theme::colors().muted))
        .child(GEMINI_SIGN_OUT)
        .into_any_element()
}
