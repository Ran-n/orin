// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 20:07:30.723963
//+ Revised: 	2026/11/18 20:07:30.723963
// -----------------------------------------------------------------------------

//! The editor of the open file: its text, its keys, and its find bar.

use anyhow::Result;
use serde_json::Value;

use crate::rendered::driver::AppDriver;

pub struct Editor<'a> {
    pub(super) app: &'a mut AppDriver,
}

/// The helper typed above `main` by [`Editor::make_programmer_edits`], as it reads once typed.
pub const TYPED_HELPER: &str = "fn helper() {}\n";

impl Editor<'_> {
    /// Click into the text and put the caret before its first character.
    pub fn go_to_start(&mut self) -> Result<()> {
        self.app.click("editor-input")?;
        self.app.press("ctrl-home")
    }

    /// Type `text` as key presses, as a person types it.
    pub fn type_text(&mut self, text: &str) -> Result<()> {
        self.app.window.type_text(text)
    }

    /// Press a shortcut such as `alt-down` through the app's keymap.
    pub fn press(&mut self, keys: &str) -> Result<()> {
        self.app.press(keys)
    }

    /// Wait until the editor's text satisfies `predicate`.
    pub fn wait_for_text(
        &mut self,
        description: &str,
        predicate: impl Fn(&str) -> bool,
    ) -> Result<Value> {
        self.app.wait_for(description, |state| {
            state["editor_text"].as_str().is_some_and(&predicate)
        })
    }

    /// Ctrl+F, then type `text` into the find bar.
    pub fn find(&mut self, text: &str) -> Result<()> {
        self.app.press("ctrl-f")?;
        self.app.window.type_text(text)
    }

    /// Escape, waiting for the find bar to close.
    pub fn close_find(&mut self) -> Result<Value> {
        self.app.press("escape")?;
        self.app
            .wait_for("closed find bar", |state| state["editor_find"].is_null())
    }

    /// Ctrl+S, waiting for the file to be saved.
    pub fn save(&mut self) -> Result<Value> {
        self.app.press("ctrl-s")?;
        self.app
            .wait_for("saved", |state| state["editor_dirty"] == false)
    }

    /// The programmer's edits of `src/main.rs`, each waited for: type a helper above `main`
    /// (its brackets closed by themselves), comment `main` out with Ctrl+/, and move that line
    /// below the next with Alt+↓.
    pub fn make_programmer_edits(&mut self) -> Result<Value> {
        self.go_to_start()?;
        self.type_text("fn helper() {}")?;
        self.press("enter")?;
        self.wait_for_text("typed helper", |text| {
            text.starts_with("fn helper() {}\nfn main() {")
        })?;
        self.press("ctrl-/")?;
        self.wait_for_text("commented main", |text| text.contains("\n// fn main() {\n"))?;
        self.press("alt-down")?;
        self.wait_for_text("moved line", |text| {
            text.contains("println!(\"after\");\n// fn main() {")
        })
    }
}
