// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 13:47:20.128335
//+ Revised: 	2026/11/23 16:00:46.085707
// -----------------------------------------------------------------------------

//! Reordering regions by dragging and from their menus, docking the terminal as a column,
//! and Reset the layout.

use super::{assert_capture, assert_regions_side_by_side};
use crate::rendered::{driver::AppDriver, state::*};
use anyhow::{Result, ensure};

/// Move the region `key` one place right from its … menu.
fn step_right(app: &mut AppDriver, key: &str) -> Result<()> {
    app.click(&format!("region-menu-{key}"))?;
    app.wait_for("region menu", |state| {
        has_control(state, "region-menu-right")
    })?;
    app.click("region-menu-right")
}

pub fn regions_reorder_and_are_remembered() -> Result<()> {
    let mut app = AppDriver::start()?;
    app.resize(1280, 800)?;
    // A click on a grip without moving changes nothing.
    app.click("move-review")?;
    ensure!(
        region_order(&app.state()?) == DEFAULT,
        "a click moved a region"
    );
    app.drag("move-review", -1000.0)?;
    app.wait_for("review first", |state| {
        region_order(state).first().map(String::as_str) == Some("review")
    })?;
    step_right(&mut app, "agents")?;
    app.wait_for("agents after the conversation", |state| {
        region_order(state) == ["review", "conversation", "agents", "documents", "terminal"]
    })?;
    dock_terminal_left_of_conversation(&mut app)?;
    let state = app.state()?;
    assert_regions_side_by_side(&state, 1280.0)?;
    assert_capture(&mut app, &state, "layout-reordered-1280")?;
    app.shutdown()?;
    let saved = app.saved_settings()?;
    let mut app = AppDriver::restart_with(&saved)?;
    app.resize(1280, 800)?;
    app.wait_for("the order as it was", |state| {
        region_order(state) == REORDERED
    })?;
    reset_restores_the_default(&mut app)?;
    app.shutdown()
}

/// Supervisor's own order; the documents keep their place in it while none is open.
const DEFAULT: [&str; 5] = ["agents", "conversation", "review", "documents", "terminal"];

/// The order the test leaves: review, the terminal as a column, conversation, agents.
const REORDERED: [&str; 5] = ["review", "terminal", "conversation", "agents", "documents"];

fn dock_terminal_left_of_conversation(app: &mut AppDriver) -> Result<()> {
    // The terminal opens as a column; its menu docks it at the bottom and back, then steps it
    // left of the conversation.
    app.press("ctrl-`")?;
    app.wait_for("terminal open as a column", |state| {
        has_control(state, "region-menu-terminal") && state["layout"]["terminal_dock"] == "column"
    })?;
    for dock in ["bottom", "column"] {
        app.click("region-menu-terminal")?;
        app.wait_for("terminal menu", |state| {
            has_control(state, "region-menu-dock")
        })?;
        app.click("region-menu-dock")?;
        app.wait_for("terminal docked", |state| {
            state["layout"]["terminal_dock"] == dock
        })?;
    }
    for _ in 0..2 {
        app.click("region-menu-terminal")?;
        app.wait_for("terminal menu", |state| {
            has_control(state, "region-menu-left")
        })?;
        app.click("region-menu-left")?;
    }
    app.wait_for("terminal before the conversation", |state| {
        region_order(state) == REORDERED
    })?;
    Ok(())
}

fn reset_restores_the_default(app: &mut AppDriver) -> Result<()> {
    // Reset the layout restores the default order, widths and the closed terminal column.
    app.click("open-settings")?;
    app.wait_for("settings page", |state| state["page"] == "settings")?;
    app.click("settings-section-layout")?;
    app.wait_for("layout section", |state| {
        control_enabled(state, "reset-layout") == Some(true)
    })?;
    app.click("reset-layout")?;
    app.wait_for("default layout", |state| {
        region_order(state) == DEFAULT
            && state["layout"]["terminal_open"] == false
            && state["layout"]["terminal_dock"] == "column"
    })?;
    Ok(())
}
