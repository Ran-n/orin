// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/15 21:40:54.090097
//+ Revised: 	2026/11/18 12:57:34.569250
// -----------------------------------------------------------------------------

//! Settings › Accounts: checking each agent's sign-in and asking the window to start it in the
//! terminal.

use super::{AccountsEvent, AccountsSection};
use crate::{
    agent_list::AgentList, assets::Icon, controls::ControlSpec, shared::SharedAccess, theme,
    widgets::setting,
};
use gpui::{AnyElement, Context, Div, div, prelude::*, rgb};
use orin_agents::{Provider, accounts};

/// The page's opening paragraph. A definite width lets it measure its wrapped height before layout.
fn account_intro() -> Div {
    div()
        .w_full()
        .whitespace_normal()
        .text_color(rgb(theme::colors().muted))
        .child(
            "Orin has no account of its own. Each agent signs in with its own tool; this page \
             shows what each agent reports and can start its sign-in in the terminal.",
        )
}

impl AccountsSection {
    /// Start `provider`'s own sign-in in the terminal, where the user answers its prompts; the
    /// window closes the page and types it.
    pub fn sign_in(&mut self, provider: Provider, cx: &mut Context<Self>) {
        let Some(cli) = self
            .agent_list
            .read(cx)
            .account(provider)
            .and_then(|account| account.cli.clone())
        else {
            return;
        };
        if !self.project_open || self.closing(cx) {
            return;
        }
        let Some(command) = accounts::sign_in_command_line(provider, &cli) else {
            self.refuse_sign_in(provider, cx);
            return;
        };
        self.start_sign_in(provider, &command, cx);
    }

    /// Hand the sign-in command to the window, then check the account again once it has run.
    fn start_sign_in(&mut self, provider: Provider, command: &str, cx: &mut Context<Self>) {
        tracing::info!(target: "orin::accounts", provider = provider.label(), "sign-in started in the terminal");
        // Once signed in, the account has to be checked again.
        self.agent_list.update(cx, AgentList::forget_accounts);
        cx.emit(AccountsEvent::SignIn(format!("{command}\r")));
    }

    /// Say why `provider`'s sign-in can't be typed for the user.
    fn refuse_sign_in(&mut self, provider: Provider, cx: &mut Context<Self>) {
        tracing::warn!(target: "orin::accounts", provider = provider.label(), "sign-in path can't be typed safely");
        self.fail(
            format!(
                "The {} command's path contains %, which the terminal would change. \
             Run its sign-in yourself in the terminal.",
                provider.cli()
            ),
            cx,
        );
        cx.notify();
    }

    pub(super) fn account_settings(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        let mut elements = vec![
            account_intro().into_any_element(),
            self.check_accounts_row(cx),
        ];
        elements.extend(Provider::ALL.map(|provider| self.account_card(provider, cx)));
        elements.push(self.tool_folders_setting(cx));
        elements
    }

    fn check_accounts_row(&self, cx: &Context<Self>) -> AnyElement {
        div()
            .flex()
            .child(self.check_accounts_button(cx))
            .into_any_element()
    }

    fn tool_folders_setting(&self, cx: &Context<Self>) -> AnyElement {
        setting(
            "Tool folders",
            "Orin runs the agents' command-line tools, not their VS Code extensions, and needs \
             Node.js to run their adapters. If a tool is installed outside the usual places, add \
             the folder that contains claude, codex, gemini, or npx.",
            self.tool_folders(cx),
        )
    }

    fn check_accounts_button(&self, cx: &Context<Self>) -> AnyElement {
        let checking = self.agent_list.read(cx).accounts_checking;
        ControlSpec::new("account-refresh", &self.controls, cx)
            .enabled(!checking && !self.closing(cx))
            .tooltip("Ask each agent for its sign-in status again")
            .icon_text(
                Icon::Refresh,
                if checking {
                    "Checking…"
                } else {
                    "Check again"
                },
                |view, _, cx| view.refresh_tools(cx),
            )
    }
}
