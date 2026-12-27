/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:37.630068
+ Revised: 	2026/12/27 03:43:35.093012
*/

//! Reading what each agent's CLI says about its sign-in.

use super::{Environment, SignIn};
use crate::{Words, texts::accounts as texts};
use serde_json::Value;

/// How Codex says it has no sign-in; it exits with an error then, as it does for a broken setup.
const CODEX_SIGNED_OUT: &str = "not logged in";

/// Read `claude auth status --json`: `loggedIn`, plus the email or method to show.
pub fn claude_status(stdout: &str) -> SignIn {
    let Ok(value) = serde_json::from_str::<Value>(stdout.trim()) else {
        return SignIn::Unknown(Words::new(texts::claude_unreadable));
    };
    match value.get("loggedIn").and_then(Value::as_bool) {
        Some(true) => SignIn::SignedIn(
            ["email", "authMethod"]
                .iter()
                .find_map(|key| value.get(*key).and_then(Value::as_str))
                .filter(|detail| !detail.is_empty())
                .map(Words::from),
        ),
        Some(false) => SignIn::SignedOut,
        None => SignIn::Unknown(Words::new(texts::claude_unreadable)),
    }
}

/// What a status command printed, and whether it succeeded.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CliOutput {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

/// Read `codex login status`: it succeeds and describes the login when signed in, and fails saying
/// so when signed out. Any other failure says nothing about the sign-in.
pub fn codex_status(output: &CliOutput) -> SignIn {
    let first_line = |text: &str| {
        text.lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .map(Words::from)
    };
    let says_signed_out = |text: &str| text.to_lowercase().contains(CODEX_SIGNED_OUT);
    if output.success {
        SignIn::SignedIn(first_line(&output.stdout).or_else(|| first_line(&output.stderr)))
    } else if says_signed_out(&output.stdout) || says_signed_out(&output.stderr) {
        SignIn::SignedOut
    } else {
        SignIn::Unknown(Words::new(texts::codex_failed))
    }
}

/// Gemini CLI has no status command: an API key or its Google sign-in file means signed in.
pub fn gemini_status(environment: &Environment) -> SignIn {
    if environment.gemini_api_key {
        return SignIn::SignedIn(Some(Words::new(texts::api_key)));
    }
    match environment.home.as_deref() {
        Some(home) if home.join(".gemini").join("oauth_creds.json").is_file() => {
            SignIn::SignedIn(Some(Words::new(texts::google_account)))
        }
        Some(_) => SignIn::SignedOut,
        None => SignIn::Unknown(Words::new(texts::no_home)),
    }
}
