/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.035457
+ Revised: 	2026/12/02 20:55:00.987596
*/

//! Unread marks: a session whose turn ends while another is shown gets a dot and a bold title in
//! Supervisor's list, a dot on its Mission control tile, and loses them once shown; Mark as unread
//! on a row's menu marks one by hand; in the dark and the light theme.

use super::{capture, diff_shown, has, list::start_another, prompt};
use crate::rendered::driver::AppDriver;
use anyhow::{Context, Result};
use serde_json::Value;

fn status(state: &Value, index: usize) -> &Value {
    &state["agent_sessions"][index]["status"]
}

fn unread(state: &Value, index: usize) -> bool {
    state["unread_agents"]
        .as_array()
        .is_some_and(|unread| unread.iter().any(|at| at == index))
}

pub fn sessions_with_news_are_marked_unread() -> Result<()> {
    for theme in ["dark", "light"] {
        let mut app = AppDriver::start_with_agent()?;
        app.resize(1280, 800)?;
        if theme == "light" {
            app.title_bar().open_settings()?;
            app.settings().choose_theme("light")?;
            app.settings().close()?;
        }
        news_out_of_sight(&mut app, theme)?;
        marked_by_hand(&mut app, theme)?;
        app.shutdown()?;
    }
    Ok(())
}

/// The second session asks, the first is shown, then the second's turn ends from its tile.
fn news_out_of_sight(app: &mut AppDriver, theme: &str) -> Result<()> {
    app.click("start-orin")?;
    app.wait_for("first session ready", |state| status(state, 0) == "Ready")?;
    start_another(app)?;
    prompt(app, "Please update the main program.")?;
    app.wait_for("the second agent asks", |state| {
        status(state, 1) == "WaitingPermission"
    })?;
    app.click("agent-session-0")?;
    app.wait_for("the first shown", |state| state["active_agent"] == 0)?;
    app.click("open-settings")?;
    app.click("settings-section-layout")?;
    app.click("layout-mission")?;
    app.press("escape")?;
    let state = app.wait_for("both tiles", |state| {
        has(state, "agent-tile-0") && has(state, "agent-tile-1")
    })?;
    let allow = state["controls"]
        .as_array()
        .context("no controls")?
        .iter()
        .filter_map(|control| control["id"].as_str())
        .find(|id| id.starts_with("tile-1-permission-") && id.ends_with("allow-once"))
        .context("the tile shows no Allow button")?
        .to_owned();
    app.click(&allow)?;
    let state = app.wait_for("the second's turn over, unread", |state| {
        status(state, 1) == "Ready" && unread(state, 1)
    })?;
    // Two tiles leave Mission control mostly background.
    let name = format!("agent-unread-mission-{theme}-1280");
    crate::rendered::assertions::assert_sparse_screen(app, &state, &name)?;
    app.click("open-settings")?;
    app.click("settings-section-layout")?;
    app.click("layout-supervisor")?;
    app.press("escape")?;
    let state = app.wait_for("the list again", |state| has(state, "agent-session-1"))?;
    capture(app, &state, &format!("agent-unread-list-{theme}-1280"))?;
    app.click("agent-session-1")?;
    app.wait_for("read once shown", |state| !unread(state, 1))?;
    Ok(())
}

/// Mark as unread on the shown row's menu marks it at once.
fn marked_by_hand(app: &mut AppDriver, theme: &str) -> Result<()> {
    app.right_click("agent-session-1")?;
    let state = app.wait_for("the row's menu", |state| {
        has(state, "agent-row-unread") && diff_shown(state)
    })?;
    capture(app, &state, &format!("agent-row-menu-unread-{theme}-1280"))?;
    app.click("agent-row-unread")?;
    app.wait_for("marked unread", |state| unread(state, 1))?;
    Ok(())
}
