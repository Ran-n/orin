/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 12:23:28.130044
+ Revised: 	2026/12/27 04:11:53.060115
*/

//! Which agents are installed, and whether each is signed in, checked off the UI thread.

use super::AgentList;
use crate::{
    events::{Event, EventSender},
    providers,
    shared::SharedAccess,
};
use gpui::Context;
use orin_agents::{
    Provider, ProviderStatus, Words,
    accounts::{self, Account, Environment, SignIn},
};
use orin_process::outcome;
use std::ffi::OsString;

/// Why a sign-in is unknown when the check itself broke, for the log and to tell it from what an
/// agent's CLI reports; [`unknown_reason`] says it on screen.
const CHECK_FAILED: &str = "The check failed unexpectedly. Check again.";

/// Why a sign-in is unknown, in the language in use.
pub(super) fn unknown_reason(reason: &Words) -> String {
    // `Words` compare in English, whatever the language in use.
    if *reason == Words::from(CHECK_FAILED) {
        crate::texts::accounts::check_failed().to_owned()
    } else {
        reason.sentence()
    }
}

/// What `check` finds; every sign-in unknown when it panics, as the page waits for an answer.
fn checked(check: impl FnOnce() -> Vec<Account>) -> Vec<Account> {
    outcome("account check", check).unwrap_or_else(|_| Provider::ALL.map(unknown_account).into())
}

fn unknown_account(provider: Provider) -> Account {
    Account {
        provider,
        cli: None,
        sign_in: SignIn::Unknown(CHECK_FAILED.into()),
    }
}

/// Check every agent's sign-in in `environment` and send the result to the workspace.
fn send_account_check(environment: &Environment, sender: &EventSender) {
    let accounts = checked(|| accounts::check_all(environment));
    let checked = Event::Accounts {
        path: environment.path.clone(),
        accounts,
    };
    if sender.send(checked).is_err() {
        tracing::debug!(target: "orin::accounts", "workspace closed during the account check");
    }
}

impl AgentList {
    /// Ask every agent's CLI for its sign-in status, off the UI thread.
    pub fn refresh_accounts(&mut self, cx: &mut Context<Self>) {
        if self.accounts_checking || self.closing(cx) {
            return;
        }
        let environment = self.environment.clone();
        let sender = self.sender.clone();
        let submitted = self.submit(move || send_account_check(&environment, &sender), cx);
        self.accounts_checking = submitted;
        cx.notify();
    }

    /// Check the sign-ins once, when something first needs them.
    pub fn check_accounts_once(&mut self, cx: &mut Context<Self>) {
        if self.accounts.is_none() {
            self.refresh_accounts(cx);
        }
    }

    /// Forget the sign-ins, so the next look checks them again (after a sign-in, say).
    pub fn forget_accounts(&mut self, cx: &mut Context<Self>) {
        self.accounts = None;
        self.accounts_stale = self.accounts_checking;
        cx.notify();
    }

    /// Sign-ins checked against an older tool path, or by a check that began before they were
    /// forgotten, are stale, so they are checked again.
    pub fn accounts_found(
        &mut self,
        path: Option<OsString>,
        accounts: Vec<Account>,
        cx: &mut Context<Self>,
    ) {
        self.accounts_checking = false;
        let stale = std::mem::take(&mut self.accounts_stale);
        if path == self.environment.path && !stale {
            self.accounts = Some(accounts);
            self.probe_unknown_models(cx);
            cx.notify();
            return;
        }
        self.refresh_accounts(cx);
    }

    pub fn account(&self, provider: Provider) -> Option<&Account> {
        self.accounts
            .as_ref()?
            .iter()
            .find(|account| account.provider == provider)
    }

    /// Look again for each agent's tool, so one installed since the start is offered.
    pub fn refresh_providers(&mut self, cx: &mut Context<Self>) {
        let sender = self.sender.clone();
        let path = self.environment.path.clone();
        self.submit(
            move || {
                let providers = providers::probe_all_in(path.as_deref());
                if sender.send(Event::Providers { path, providers }).is_err() {
                    tracing::debug!("Workspace closed during provider refresh");
                }
            },
            cx,
        );
    }

    /// The tools found on `path`; a search on a path since replaced is ignored.
    pub fn providers_found(
        &mut self,
        path: Option<OsString>,
        providers: Vec<(Provider, ProviderStatus)>,
        cx: &mut Context<Self>,
    ) {
        if path != self.environment.path {
            return;
        }
        self.providers = providers;
        self.use_test_agent();
        cx.notify();
    }

    /// Agents and their CLIs run with `path` from now on: look for the tools and sign-ins again.
    pub fn use_tool_path(&mut self, path: Option<OsString>, cx: &mut Context<Self>) {
        self.environment.path = path;
        self.refresh_providers(cx);
        self.accounts = None;
        self.refresh_accounts(cx);
    }

    /// Under the test driver, the fixture at `path` stands in for `engines` and no other engine is
    /// offered.
    #[cfg(any(all(test, feature = "test-support"), feature = "agent-fixture"))]
    pub fn set_test_agent(&mut self, path: std::path::PathBuf, engines: Vec<Provider>) {
        self.test_agent = Some(path);
        self.test_engines = engines;
        self.use_test_agent();
    }

    fn use_test_agent(&mut self) {
        let Some(path) = self.test_agent.clone() else {
            return;
        };
        let engines = self.test_engines.clone();
        for (provider, status) in &mut self.providers {
            let stands_in = engines.contains(provider);
            status.available = stands_in;
            status.executable = stands_in.then(|| path.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{CHECK_FAILED, checked, unknown_reason};
    use crate::texts::accounts::check_failed;
    use orin_agents::{Provider, accounts::SignIn};
    use orin_i18n::{Language, within};

    #[test]
    fn regression_an_account_check_that_panics_still_answers() {
        // "Checking…" stayed, and Check again stayed disabled.
        let accounts = checked(|| panic!("failure under test"));
        let providers: Vec<_> = accounts.iter().map(|account| account.provider).collect();
        assert_eq!(providers, Provider::ALL);
        for account in accounts {
            let SignIn::Unknown(reason) = account.sign_in else {
                panic!("the sign-in is unknown");
            };
            assert_eq!(unknown_reason(&reason), reason.to_string());
            within(Language::Galician, || {
                assert_eq!(unknown_reason(&reason), check_failed());
                assert_eq!(reason.to_string(), CHECK_FAILED);
            });
        }
    }
}
