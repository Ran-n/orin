// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:57.298981
//+ Revised: 	2026/11/30 00:34:29.184457
// -----------------------------------------------------------------------------

//! Settings › Accounts' Orin account card: its fields, its buttons, and the state it reaches.

use anyhow::Result;
use serde_json::Value;
use std::{cell::RefCell, thread, time::Duration};

use crate::rendered::{driver::AppDriver, state::has_control};

pub struct OrinAccount<'a> {
    pub(super) app: &'a mut AppDriver,
}

impl OrinAccount<'_> {
    /// Open Settings › Accounts from the title bar's menu, signed out, and wait for the card's one
    /// row: Sign in and Create account.
    pub fn open_offer(&mut self) -> Result<Value> {
        self.app.title_bar().open_account_menu()?;
        self.app.click("account-menu-sign-in")?;
        self.app.wait_for("the Orin account card", |state| {
            state["settings_page"] == "accounts" && has_control(state, "orin-account-mode-sign-in")
        })
    }

    /// Open the card as [`Self::open_offer`] does, then its sign-in form.
    pub fn open_signed_out(&mut self) -> Result<Value> {
        self.open_offer()?;
        self.open_sign_in_form()
    }

    /// Press Sign in on the signed-out card and wait for its form.
    pub fn open_sign_in_form(&mut self) -> Result<Value> {
        self.choose_mode("sign-in")?;
        self.wait_until("signed_out", "sign-in")
    }

    /// After signing out or deleting: the card is back to its one row; open the sign-in form.
    pub fn signed_out_again(&mut self) -> Result<Value> {
        self.wait_until("signed_out", "mode-sign-in")?;
        self.open_sign_in_form()
    }

    /// Click the field `id` names and type `text` into it, as a person does, then wait for the card
    /// to settle: a hint that goes once a field is filled moves the fields below it, and the next
    /// click must find them where they are drawn.
    pub fn type_into(&mut self, id: &str, text: &str) -> Result<()> {
        self.app.click(id)?;
        self.app.window.type_text(text)?;
        self.settle()
    }

    /// Click the field `id` names, select what it holds and type `text` over it.
    pub fn replace_in(&mut self, id: &str, text: &str) -> Result<()> {
        self.app.click(id)?;
        self.app.press("ctrl-a")?;
        self.app.window.type_text(text)?;
        self.settle()
    }

    /// Wait until two frames in a row place the controls alike.
    fn settle(&mut self) -> Result<()> {
        thread::sleep(Duration::from_millis(150));
        let last = RefCell::new(Value::Null);
        self.app.wait_for("the card to settle", |state| {
            let controls = state["controls"].clone();
            last.replace(controls) == state["controls"]
        })?;
        Ok(())
    }

    /// Sign in or Create account, at the top of the signed-out card.
    pub fn choose_mode(&mut self, mode: &str) -> Result<()> {
        self.app.click(&format!("orin-account-mode-{mode}"))
    }

    /// Press the card's button `id` (without its `orin-account-` prefix).
    pub fn press(&mut self, id: &str) -> Result<()> {
        self.app.click(&format!("orin-account-{id}"))
    }

    /// Wait until the account is in `phase` (`signed_out`, `recovery_code`, `signed_in`, …) with
    /// its buttons drawn; `drawn` names one of them.
    pub fn wait_until(&mut self, phase: &str, drawn: &str) -> Result<Value> {
        let control = format!("orin-account-{drawn}");
        self.app.wait_for(&format!("the account {phase}"), |state| {
            state["orin_account"]["state"] == phase && has_control(state, &control)
        })
    }
}

/// The last notice's code the card shows, if any.
pub fn notice(state: &Value) -> Option<&str> {
    state["orin_account"]["error"].as_str()
}

#[cfg(test)]
mod tests {
    use super::notice;

    #[test]
    fn the_notice_is_read_from_the_account_s_state() {
        let state = serde_json::json!({"orin_account": {"error": "wrong_credentials"}});
        assert_eq!(notice(&state), Some("wrong_credentials"));
        assert_eq!(notice(&serde_json::json!({"orin_account": {}})), None);
    }
}
