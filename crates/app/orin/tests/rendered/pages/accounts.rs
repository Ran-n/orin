// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 20:07:30.292604
//+ Revised: 	2026/11/18 20:07:30.292604
// -----------------------------------------------------------------------------

//! Settings › Accounts: each agent's card, its sign-in, and its tool folders.

use anyhow::Result;
use serde_json::Value;

use crate::rendered::{driver::AppDriver, state::control_enabled};

pub struct Accounts<'a> {
    pub(super) app: &'a mut AppDriver,
}

impl Accounts<'_> {
    /// Open Accounts as a person does, from the title bar's Accounts menu, and wait for the frame
    /// that draws the checked accounts (controls are measured when drawn).
    pub fn open_from_menu(&mut self) -> Result<Value> {
        self.app.title_bar().open_account_menu()?;
        self.app.click("account-menu-manage")?;
        self.app.wait_for("accounts checked and drawn", |state| {
            state["settings_page"] == "accounts"
                && state["accounts"].is_array()
                && control_enabled(state, "account-sign-in-codex").is_some()
                && !state["accounts_checking"].as_bool().unwrap_or(true)
                && control_enabled(state, "account-refresh") == Some(true)
        })
    }

    /// The agent's Sign in button, which runs its CLI's login in the terminal.
    pub fn sign_in(&mut self, agent: &str) -> Result<()> {
        self.app.click(&format!("account-sign-in-{agent}"))
    }
}

/// The sign-in state the accounts page reports for `agent` (`no_cli`, `signed_out`, …).
pub fn sign_in_state<'a>(state: &'a Value, agent: &str) -> Option<&'a str> {
    state["accounts"]
        .as_array()?
        .iter()
        .find(|account| account["id"] == agent)?["sign_in"]["state"]
        .as_str()
}

#[cfg(test)]
mod tests {
    use super::sign_in_state;

    #[test]
    fn each_agent_reports_its_own_sign_in() {
        let state = serde_json::json!({"accounts": [
            {"id": "claude", "sign_in": {"state": "no_cli"}},
            {"id": "codex", "sign_in": {"state": "signed_out"}},
        ]});
        assert_eq!(sign_in_state(&state, "codex"), Some("signed_out"));
        assert_eq!(sign_in_state(&state, "claude"), Some("no_cli"));
    }

    #[test]
    fn an_agent_without_a_card_has_no_sign_in() {
        let state = serde_json::json!({"accounts": []});
        assert_eq!(sign_in_state(&state, "gemini"), None);
    }
}
