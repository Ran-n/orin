/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/12 09:16:12.335154
+ Revised: 	2026/12/27 03:43:34.891401
*/

//! Agent sign-in status, as each agent's own CLI reports it.
//!
//! An agent's sign-in is its own, apart from the optional Orin account. Orin asks
//! `claude auth status` and `codex login status`, and for Gemini CLI it only checks whether a
//! Google sign-in file or API key exists. It never reads, stores, or sends credentials.

mod run;
mod sign_in;
mod status;

pub use sign_in::{sign_in_command_line, sign_out_command_line};
pub use status::{CliOutput, claude_status, codex_status, gemini_status};

use super::Provider;
use crate::{Words, texts::accounts as texts};
use orin_process::{cancel::Cancel, launch};
use run::run;
use serde::Serialize;
use std::{
    env,
    ffi::OsString,
    path::{Path, PathBuf},
    thread,
};

/// The environment variables that hold a Gemini API key.
const GEMINI_KEYS: [&str; 2] = ["GEMINI_API_KEY", "GOOGLE_API_KEY"];
const CLAUDE_STATUS: &[&str] = &["auth", "status", "--json"];
const CODEX_STATUS: &[&str] = &["login", "status"];

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "state", content = "detail", rename_all = "snake_case")]
pub enum SignIn {
    /// Signed in; the detail is what the agent reports, such as the account email or method.
    SignedIn(Option<Words>),
    SignedOut,
    /// The agent's CLI is not on `PATH`, so Orin can neither check nor start a sign-in.
    NoCli,
    /// The status could not be determined; the detail says why.
    Unknown(Words),
}

impl SignIn {
    /// The state's name, without its detail (which can hold the account's email), for the log.
    pub fn name(&self) -> &'static str {
        match self {
            Self::SignedIn(_) => "signed_in",
            Self::SignedOut => "signed_out",
            Self::NoCli => "no_cli",
            Self::Unknown(_) => "unknown",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Account {
    pub provider: Provider,
    /// The agent CLI used for status and sign-in, when installed.
    pub cli: Option<PathBuf>,
    pub sign_in: SignIn,
}

impl Provider {
    /// The agent's own command-line tool (the ACP adapter is a separate program).
    pub fn cli(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Codex => "codex",
            Self::Gemini => "gemini",
        }
    }

    /// Arguments that start the agent's own interactive sign-in.
    pub fn sign_in_args(self) -> &'static [&'static str] {
        match self {
            Self::Claude => &["auth", "login"],
            Self::Codex => &["login"],
            // Gemini CLI asks how to sign in when it starts without credentials.
            Self::Gemini => &[],
        }
    }

    /// The arguments of the agent's own sign-out; `None` for Gemini CLI, which has none (its
    /// sign-in lives in `~/.gemini/oauth_creds.json`). Checked with each CLI's `--help` on
    /// 2026-12-02.
    pub fn sign_out_args(self) -> Option<&'static [&'static str]> {
        match self {
            Self::Claude => Some(&["auth", "logout"]),
            Self::Codex => Some(&["logout"]),
            Self::Gemini => None,
        }
    }
}

/// Where the account checks look: the search path for CLIs and the home folder.
#[derive(Clone, Debug)]
pub struct Environment {
    pub path: Option<OsString>,
    pub home: Option<PathBuf>,
    pub gemini_api_key: bool,
}

impl Environment {
    pub fn current() -> Self {
        Self {
            path: env::var_os("PATH"),
            home: directories::BaseDirs::new().map(|dirs| dirs.home_dir().to_owned()),
            gemini_api_key: GEMINI_KEYS
                .iter()
                .any(|name| env::var_os(name).is_some_and(|value| !value.is_empty())),
        }
    }
}

/// Check every agent at once; each check runs its own CLI.
pub fn check_all(environment: &Environment) -> Vec<Account> {
    check_all_with(environment, check)
}

/// Run `checker` for every agent at once; one whose check panics is reported as unknown. What
/// cancels the caller cancels every check.
pub fn check_all_with(
    environment: &Environment,
    checker: impl Fn(Provider, &Environment) -> Account + Sync,
) -> Vec<Account> {
    // A thread starts under a flag of its own, so each check is handed the caller's.
    let cancel = &Cancel::current();
    let checker = &checker;
    thread::scope(|scope| {
        let checks = Provider::ALL
            .map(|provider| scope.spawn(move || cancel.scope(|| checker(provider, environment))));
        checks
            .into_iter()
            .zip(Provider::ALL)
            .map(|(check, provider)| check.join().unwrap_or_else(|_| unchecked(provider)))
            .collect()
    })
}

/// The account of an agent whose check panicked.
fn unchecked(provider: Provider) -> Account {
    tracing::error!(target: "orin::accounts", provider = provider.label(), "account check panicked");
    Account {
        provider,
        cli: None,
        sign_in: SignIn::Unknown(Words::new(texts::check_failed)),
    }
}

pub fn check(provider: Provider, environment: &Environment) -> Account {
    let cli = launch::resolve(Path::new(provider.cli()), environment.path.as_deref());
    let sign_in = sign_in_state(provider, cli.as_deref(), environment);
    tracing::info!(
        target: "orin::accounts",
        provider = provider.label(),
        installed = cli.is_some(),
        state = sign_in.name(),
        "agent account checked"
    );
    Account {
        provider,
        cli,
        sign_in,
    }
}

/// Ask the agent's CLI whether it is signed in.
fn sign_in_state(provider: Provider, cli: Option<&Path>, environment: &Environment) -> SignIn {
    let Some(cli) = cli else {
        return SignIn::NoCli;
    };
    let state = match provider {
        Provider::Claude => {
            run(cli, CLAUDE_STATUS, environment).map(|output| claude_status(&output.stdout))
        }
        Provider::Codex => run(cli, CODEX_STATUS, environment).map(|output| codex_status(&output)),
        Provider::Gemini => Ok(gemini_status(environment)),
    };
    state.unwrap_or_else(SignIn::Unknown)
}
