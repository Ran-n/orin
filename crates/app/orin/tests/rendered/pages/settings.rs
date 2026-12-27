/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 20:07:31.692813
+ Revised: 	2026/12/27 04:48:51.854104
*/

//! The Settings page: its sections, the appearance choices, and resetting the layout.

use anyhow::{Context, Result};
use serde_json::Value;

use crate::rendered::{
    driver::AppDriver,
    state::{first_control_with_prefix, has_control},
};

pub struct Settings<'a> {
    pub(super) app: &'a mut AppDriver,
}

/// The prefix of each installed font's entry in the code font list.
const CODE_FONT_OPTION: &str = "font-code-option:";

impl Settings<'_> {
    /// Show the section `name` (`appearance`, `layout`, `accounts`, `updates`, `about`).
    pub fn section(&mut self, name: &str) -> Result<Value> {
        self.app.click(&format!("settings-section-{name}"))?;
        self.app
            .wait_for("settings section", |state| state["settings_page"] == name)
    }

    /// Appearance › Theme: choose `theme` (such as `light`) and wait for it to apply.
    pub fn choose_theme(&mut self, theme: &str) -> Result<Value> {
        self.app.click(&format!("theme-{theme}"))?;
        self.app
            .wait_for("theme applied", |state| state["theme"] == theme)
    }

    /// Appearance › Language: open the list.
    pub fn open_languages(&mut self) -> Result<Value> {
        self.app.click("language-toggle")?;
        self.app
            .wait_for("the languages", |state| has_control(state, "language-gl"))
    }

    /// Appearance › Language: choose the one `code` names (such as `gl`) and wait for it to apply.
    pub fn choose_language(&mut self, code: &str) -> Result<Value> {
        self.open_languages()?;
        self.app.click(&format!("language-{code}"))?;
        self.app
            .wait_for("language applied", |state| state["language"] == code)
    }

    /// Appearance › Text size: one step larger. It is the page's last setting, below the window's edge once
    /// the text has grown.
    pub fn larger_text(&mut self) -> Result<()> {
        self.app.scroll_below("font-code-toggle", 0., -20)?;
        self.app.click("text-larger")
    }

    /// Appearance › Code font: open the list and choose its first installed font. Returns the
    /// font's name and the state once it is chosen.
    pub fn choose_first_code_font(&mut self) -> Result<(String, Value)> {
        self.app.click("font-code-toggle")?;
        let state = self.app.wait_for("font list", |state| {
            state["font_count"].as_u64().is_some_and(|count| count > 0)
        })?;
        let option = first_control_with_prefix(&state, CODE_FONT_OPTION)
            .context("no installed font is offered")?;
        let font = font_of(&option).to_owned();
        self.app.click(&option)?;
        let state = self.app.wait_for("code font chosen", |state| {
            state["code_font"] == font.as_str()
        })?;
        Ok((font, state))
    }

    /// Layout › Reset layout, waiting for the default regions.
    pub fn reset_layout(&mut self) -> Result<Value> {
        self.app.click("reset-layout")?;
        self.app.wait_for("default layout", |state| {
            state["layout"]["regions"]["agents"]["visible"] == true
        })
    }

    /// The page's close button, back to the regions.
    pub fn close(&mut self) -> Result<Value> {
        self.app.click("settings-close")?;
        self.app
            .wait_for("regions again", |state| state["settings_page"].is_null())
    }
}

/// Whether an entry of the code font list is still drawn, so the list is open.
pub fn font_list_open(state: &Value) -> bool {
    first_control_with_prefix(state, CODE_FONT_OPTION).is_some()
}

/// The font a code font list entry names.
fn font_of(option: &str) -> &str {
    option.trim_start_matches(CODE_FONT_OPTION)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_font_entry_names_its_font() {
        assert_eq!(font_of("font-code-option:Cascadia Mono"), "Cascadia Mono");
    }

    #[test]
    fn the_font_list_is_open_while_an_entry_is_drawn() {
        let open = serde_json::json!({"controls": [{"id": "font-code-option:Consolas"}]});
        let closed = serde_json::json!({"controls": [{"id": "font-code-toggle"}]});
        assert!(font_list_open(&open));
        assert!(!font_list_open(&closed));
    }
}
