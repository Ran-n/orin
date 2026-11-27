// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 15:40:35.311053
//+ Revised: 	2026/11/25 19:50:52.683875
// -----------------------------------------------------------------------------

//! Account checks as a whole: a check that panics is reported as unknown while the others still
//! finish, and every check is logged with its agent and whether its CLI is installed.

use orin_agents::{
    Provider,
    accounts::{self, Account, Environment, SignIn},
};
use orin_process::cancel::Cancel;
use std::{path::Path, sync::Mutex};
use tempfile::TempDir;

/// A search path that holds no agent CLIs.
fn empty_environment(folder: &Path) -> Environment {
    Environment {
        path: Some(folder.as_os_str().to_owned()),
        home: Some(folder.to_owned()),
        gemini_api_key: false,
    }
}

#[test]
fn integration_a_panicking_check_is_reported_as_unknown_and_the_others_still_finish() {
    let folder = TempDir::new().unwrap();
    let environment = empty_environment(folder.path());
    let accounts = accounts::check_all_with(&environment, |provider, environment| {
        if provider == Provider::Codex {
            panic!("the check broke");
        }
        accounts::check(provider, environment)
    });
    assert_eq!(accounts.len(), Provider::ALL.len());
    let codex = accounts
        .iter()
        .find(|account| account.provider == Provider::Codex)
        .expect("codex is still listed");
    assert_eq!(codex.cli, None);
    assert_eq!(
        codex.sign_in,
        SignIn::Unknown("The check failed unexpectedly.".into())
    );
    for account in accounts
        .iter()
        .filter(|account| account.provider != Provider::Codex)
    {
        assert_eq!(account.sign_in, SignIn::NoCli, "{:?}", account.provider);
    }
}

#[test]
fn regression_quitting_cancels_every_account_check() {
    // Each check runs on a thread of its own, which didn't inherit the flag of the job that
    // started it: quitting waited its whole limit for a check that hung.
    let folder = TempDir::new().unwrap();
    let environment = empty_environment(folder.path());
    let cancelled = Mutex::new(Vec::new());
    let quitting = Cancel::new();
    quitting.cancel();
    quitting.scope(|| {
        accounts::check_all_with(&environment, |provider, _| {
            cancelled
                .lock()
                .unwrap()
                .push(Cancel::current().is_cancelled());
            Account {
                provider,
                cli: None,
                sign_in: SignIn::NoCli,
            }
        })
    });
    assert_eq!(cancelled.into_inner().unwrap(), [true; 3]);
}

#[test]
fn integration_each_agent_names_its_cli_and_the_arguments_that_start_its_sign_in() {
    assert_eq!(Provider::Claude.cli(), "claude");
    assert_eq!(Provider::Codex.cli(), "codex");
    assert_eq!(Provider::Gemini.cli(), "gemini");
    assert_eq!(Provider::Claude.sign_in_args(), ["auth", "login"]);
    assert_eq!(Provider::Codex.sign_in_args(), ["login"]);
    assert!(Provider::Gemini.sign_in_args().is_empty());
}
