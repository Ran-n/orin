/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/15 21:40:54.090097
+ Revised: 	2026/12/02 16:35:27.325510
*/

//! Settings › Accounts: checking each agent's sign-in and asking the window to start it in the
//! terminal.

use super::{AccountsEvent, AccountsSection};
use crate::{
    agent_list::AgentList,
    assets::Icon,
    controls::ControlSpec,
    shared::SharedAccess,
    theme,
    widgets::{section_heading, setting},
};
use gpui::{AnyElement, Context, prelude::*};
use orin_agents::{Provider, accounts};

/// What the Agent accounts heading says under its name.
const AGENT_ACCOUNTS: &str = "Each agent signs in with its own command-line tool. Orin shows what \
    each one reports and can start its sign-in in the terminal.";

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
        vec![self.agent_accounts(cx), self.tool_folders_setting(cx)]
    }

    /// The Agent accounts heading, with Check again at its right end, over the agents' list.
    fn agent_accounts(&self, cx: &Context<Self>) -> AnyElement {
        let heading = section_heading(
            "Agent accounts",
            AGENT_ACCOUNTS,
            Some(self.check_accounts_button(cx)),
        );
        theme::column()
            .w_full()
            .gap_3()
            .child(heading)
            .child(self.account_list(cx))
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
