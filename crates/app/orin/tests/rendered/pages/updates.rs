// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 20:07:32.382543
//+ Revised: 	2026/11/18 20:07:32.382543
// -----------------------------------------------------------------------------

//! Settings › Updates and the update banner: checking, the offer, skipping, and automatic checks.

use anyhow::Result;
use serde_json::Value;

use crate::rendered::{driver::AppDriver, state::control_enabled};

pub struct Updates<'a> {
    pub(super) app: &'a mut AppDriver,
}

/// The offer's buttons, which reach the reported state a frame after the offer itself.
const OFFER_BUTTONS: [&str; 3] = ["update-install", "update-skip", "update-dismiss"];

impl Updates<'_> {
    /// Open Settings › Updates from the title bar.
    pub fn open(&mut self) -> Result<Value> {
        self.app.title_bar().open_settings()?;
        self.app.settings().section("updates")
    }

    pub fn check_now(&mut self) -> Result<()> {
        self.app.click("update-check-now")
    }

    /// Wait for `version` to be offered in the banner, with every one of its buttons usable.
    pub fn wait_for_offer(&mut self, version: &str) -> Result<Value> {
        self.app
            .wait_for("offered update and its buttons", |state| {
                offered(state, version)
            })
    }

    /// Wait for a check to end with its status saying `says`.
    pub fn wait_for_status(&mut self, says: &str) -> Result<Value> {
        self.app.wait_for("finished check", |state| {
            state["update"]["checking"] == false && status(state).contains(says)
        })
    }

    /// Skip this version, waiting for the banner to go.
    pub fn skip(&mut self) -> Result<Value> {
        self.app.click("update-skip")?;
        self.app
            .wait_for("banner hidden", |state| state["update"]["banner"] == false)
    }

    /// The switch for automatic checks.
    pub fn toggle_automatic_checks(&mut self) -> Result<()> {
        self.app.click("update-auto")
    }
}

/// What Settings › Updates says about the last check.
pub fn status(state: &Value) -> &str {
    state["update"]["status"].as_str().unwrap_or_default()
}

/// Whether the banner offers `version` and its buttons are all drawn and usable.
pub fn offered(state: &Value, version: &str) -> bool {
    state["update"]["offered"] == version
        && state["update"]["banner"] == true
        && OFFER_BUTTONS
            .iter()
            .all(|id| control_enabled(state, id) == Some(true))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn offer() -> Value {
        json!({
            "update": {"offered": "9.9.0", "banner": true, "status": "Orin 9.9.0 is available"},
            "controls": OFFER_BUTTONS.map(|id| json!({"id": id, "enabled": true})),
        })
    }

    #[test]
    fn the_status_is_the_reported_text() {
        assert_eq!(status(&offer()), "Orin 9.9.0 is available");
        assert_eq!(status(&json!({})), "");
    }

    #[test]
    fn an_offer_counts_once_its_buttons_are_usable() {
        assert!(offered(&offer(), "9.9.0"));
        assert!(!offered(&offer(), "9.8.0"));
        let mut still_drawing = offer();
        still_drawing["controls"][2]["enabled"] = json!(false);
        assert!(!offered(&still_drawing, "9.9.0"));
    }
}
