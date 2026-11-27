// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 13:47:20.284192
//+ Revised: 	2026/11/17 14:02:34.254419
// -----------------------------------------------------------------------------

//! The title bar's project menu: the recent folders and Close Folder.

use super::{driver::AppDriver, state::*};
use anyhow::{Result, ensure};

/// The title bar's project menu opens a recent folder and closes it again.
pub fn project_menu_opens_a_recent_folder_and_closes_it() -> Result<()> {
    let mut app = AppDriver::start_with_recent_projects()?;
    app.resize(1280, 800)?;
    app.click("project-menu-button")?;
    let state = app.wait_for("project menu", |state| {
        has_control(state, "project-menu-recent-0")
    })?;
    ensure!(
        !has_control(&state, "project-menu-close"),
        "Close Folder without a folder"
    );
    app.click("project-menu-recent-0")?;
    app.wait_for("recent folder open", |state| {
        !state["project_root"].is_null() && state["page"].is_null()
    })?;
    app.click("project-menu-button")?;
    app.wait_for("project menu again", |state| {
        has_control(state, "project-menu-close")
    })?;
    app.click("project-menu-close")?;
    app.wait_for("folder closed", |state| state["project_root"].is_null())?;
    app.shutdown()
}
