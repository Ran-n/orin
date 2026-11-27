// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:37.630068
//+ Revised: 	2026/11/24 07:46:46.730683
// -----------------------------------------------------------------------------

//! Reading what each agent's CLI says about its sign-in.

use super::{Environment, SignIn};
use serde_json::Value;

const CLAUDE_UNREADABLE: &str = "Claude Code reported a status Orin could not read.";
const CODEX_FAILED: &str =
    "Codex could not report its sign-in. Run `codex login status` in the terminal to see why.";
/// How Codex says it has no sign-in; it exits with an error then, as it does for a broken setup.
const CODEX_SIGNED_OUT: &str = "not logged in";

/// Read `claude auth status --json`: `loggedIn`, plus the email or method to show.
pub fn claude_status(stdout: &str) -> SignIn {
    let Ok(value) = serde_json::from_str::<Value>(stdout.trim()) else {
        return SignIn::Unknown(CLAUDE_UNREADABLE.into());
    };
    match value.get("loggedIn").and_then(Value::as_bool) {
        Some(true) => SignIn::SignedIn(
            ["email", "authMethod"]
                .iter()
                .find_map(|key| value.get(*key).and_then(Value::as_str))
                .filter(|detail| !detail.is_empty())
                .map(str::to_owned),
        ),
        Some(false) => SignIn::SignedOut,
        None => SignIn::Unknown(CLAUDE_UNREADABLE.into()),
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
            .map(str::to_owned)
    };
    let says_signed_out = |text: &str| text.to_lowercase().contains(CODEX_SIGNED_OUT);
    if output.success {
        SignIn::SignedIn(first_line(&output.stdout).or_else(|| first_line(&output.stderr)))
    } else if says_signed_out(&output.stdout) || says_signed_out(&output.stderr) {
        SignIn::SignedOut
    } else {
        SignIn::Unknown(CODEX_FAILED.into())
    }
}

/// Gemini CLI has no status command: an API key or its Google sign-in file means signed in.
pub fn gemini_status(environment: &Environment) -> SignIn {
    if environment.gemini_api_key {
        return SignIn::SignedIn(Some("API key".into()));
    }
    match environment.home.as_deref() {
        Some(home) if home.join(".gemini").join("oauth_creds.json").is_file() => {
            SignIn::SignedIn(Some("Google account".into()))
        }
        Some(_) => SignIn::SignedOut,
        None => SignIn::Unknown("Your home folder could not be found.".into()),
    }
}
