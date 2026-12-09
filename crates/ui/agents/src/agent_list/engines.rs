/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 01:20:05.237148
+ Revised: 	2026/12/09 23:11:59.238039
*/

//! Orin, the one agent people start, and the engines (the agents' CLIs) it runs on: which of them
//! can run a session now, which one a new session starts on, and what Orin's sessions are called.
//!
//! Doesn't own: starting a session on an engine (`sessions.rs`) or the models each engine offers
//! (`models.rs`).

use super::{AgentList, launch::CHECKING_SIGN_INS, provider_id};
use crate::shared::SharedAccess;
use gpui::{App, Context};
use orin_agents::{AgentSnapshot, Provider, accounts::SignIn};

/// What the one agent is called, in its menu entry, its sessions and its tabs.
pub const ORIN: &str = "Orin";
/// Why Orin can't start when no engine is installed.
pub const NO_ENGINE: &str = "No agent is set up";

/// An engine's status words, as Settings › Accounts shows them.
pub const NOT_INSTALLED: &str = "Not installed";
pub const NOT_SIGNED_IN: &str = "Not signed in";

/// Whether an engine can run an Orin session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EngineState {
    Ready,
    /// It can't, for the reason given.
    Unavailable(Unavailable),
}

/// Why an engine can't be used: a few words to show under its name, and the whole reason for a
/// tooltip.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unavailable {
    pub status: &'static str,
    pub reason: String,
}

/// "Opus 4.5": the model the session runs, for beside its title in a row or a tile (every session
/// is Orin, so "Orin" isn't said again); `None` before the engine has said.
pub fn model_name(snapshot: &AgentSnapshot) -> Option<String> {
    snapshot
        .model_option()
        .map(|model| model.current_name().to_owned())
}

/// "Orin 2": the default name of the session at `index`.
pub fn session_name(index: usize) -> String {
    format!("{ORIN} {}", index + 1)
}

impl AgentList {
    /// Whether `provider` can run a session: installed, and not known to be signed out.
    pub fn engine_state(&self, provider: Provider) -> EngineState {
        if !self.installed(provider) {
            return EngineState::Unavailable(Unavailable {
                status: NOT_INSTALLED,
                reason: super::not_installed(provider),
            });
        }
        let sign_in = self.account(provider).map(|account| &account.sign_in);
        let status = match sign_in {
            _ if self.stands_in(provider) => return EngineState::Ready,
            Some(SignIn::SignedOut) => NOT_SIGNED_IN,
            Some(SignIn::NoCli) => NOT_INSTALLED,
            _ => return EngineState::Ready,
        };
        EngineState::Unavailable(Unavailable {
            status,
            reason: format!("Sign in to {} in Settings › Accounts", provider.label()),
        })
    }

    /// The engine a new Orin session starts on: the one of the last model chosen, else the first
    /// that is ready, else the first installed, whose session then asks to sign in.
    pub fn orin_engine(&self, cx: &App) -> Option<Provider> {
        let remembered = &self.settings(cx).selected_provider;
        let ready = |provider: &Provider| self.engine_state(*provider) == EngineState::Ready;
        let remembered = Provider::ALL
            .into_iter()
            .find(|provider| provider_id(*provider) == remembered.as_str())
            .filter(ready);
        remembered
            .or_else(|| Provider::ALL.into_iter().find(ready))
            .or_else(|| {
                Provider::ALL
                    .into_iter()
                    .find(|provider| self.installed(*provider))
            })
    }

    /// Why Orin can't start now, in words for its greyed-out entry; `None` when it can. Only the
    /// user's own start waits for the sign-ins: a session restored or reopened names its engine, and
    /// a chat opened with `--chat` starts at once, as before.
    pub fn orin_block(&self, cx: &App) -> Option<String> {
        match self.orin_engine(cx) {
            Some(engine) if self.checking_sign_ins(engine) => Some(CHECKING_SIGN_INS.to_owned()),
            Some(engine) => self.launch_block(engine, cx),
            None => Some(NO_ENGINE.to_owned()),
        }
    }

    /// Start an Orin session on the engine [`AgentList::orin_engine`] picks.
    pub fn launch_orin(&mut self, cx: &mut Context<Self>) {
        match self.orin_engine(cx) {
            Some(engine) => self.launch(engine, cx),
            None => self.fail(
                format!("{NO_ENGINE}. Open Settings › Accounts to set one up."),
                cx,
            ),
        }
    }

    pub(super) fn installed(&self, provider: Provider) -> bool {
        self.providers
            .iter()
            .any(|(kind, status)| *kind == provider && status.available)
    }

    /// Under the test driver, the fixture speaks for `provider`, which needs no sign-in.
    pub(super) fn stands_in(&self, provider: Provider) -> bool {
        self.test_agent.is_some() && self.test_engines.contains(&provider)
    }
}

#[cfg(all(test, feature = "test-support"))]
mod tests;
