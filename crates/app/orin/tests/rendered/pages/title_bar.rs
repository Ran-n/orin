// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 20:07:32.045615
//+ Revised: 	2026/11/18 20:07:32.045615
// -----------------------------------------------------------------------------

//! The title bar: the project menu, Home, the region toggles, Accounts and Settings.

use anyhow::Result;
use serde_json::Value;

use crate::rendered::{driver::AppDriver, state::has_control};

pub struct TitleBar<'a> {
    pub(super) app: &'a mut AppDriver,
}

impl TitleBar<'_> {
    /// The gear: the Settings page, on whichever section it last showed.
    pub fn open_settings(&mut self) -> Result<Value> {
        self.app.click("open-settings")?;
        self.app
            .wait_for("settings page", |state| state["page"] == "settings")
    }

    /// The person button: the Accounts menu.
    pub fn open_account_menu(&mut self) -> Result<Value> {
        self.app.click("open-accounts")?;
        self.app.wait_for("account menu", |state| {
            has_control(state, "account-menu-manage")
        })
    }

    pub fn open_project_menu(&mut self) -> Result<Value> {
        self.app.click("project-menu-button")?;
        self.app.wait_for("project menu", |state| {
            has_control(state, "project-menu-close")
        })
    }

    /// The project menu's button again, which closes it.
    pub fn close_project_menu(&mut self) -> Result<Value> {
        self.app.click("project-menu-button")?;
        self.app.wait_for("project menu closed", |state| {
            !has_control(state, "project-menu-open")
        })
    }

    /// Close Folder, from the project menu.
    pub fn close_folder(&mut self) -> Result<()> {
        self.open_project_menu()?;
        self.app.click("project-menu-close")
    }

    /// Home: the Welcome page, closing the project.
    pub fn go_home(&mut self) -> Result<()> {
        self.app.click("open-welcome")
    }

    pub fn toggle_review(&mut self) -> Result<()> {
        self.app.click("toggle-review")
    }

    pub fn toggle_agents(&mut self) -> Result<()> {
        self.app.click("toggle-agents")
    }
}
