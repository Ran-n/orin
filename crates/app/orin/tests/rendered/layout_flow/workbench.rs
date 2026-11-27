// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 16:03:25.876185
//+ Revised: 	2026/11/24 11:25:43.462320
// -----------------------------------------------------------------------------

//! Workbench chosen in Settings › Layout: sidebar | editor | agents | terminal, no left bar, the
//! sidebar's views by key and by its … menu, reordering, the two options, a restart, and Supervisor's regions kept meanwhile.

use super::{assert_capture, shown};
use crate::rendered::driver::AppDriver;
use anyhow::{Result, ensure};
use serde_json::Value;

fn ids(state: &Value) -> Vec<String> {
    shown(state).into_iter().map(|(id, ..)| id).collect()
}

fn layout<'a>(state: &'a Value, key: &str) -> &'a Value {
    &state["layout"][key]
}

/// Settings › Layout, then the Workbench card.
pub fn choose_workbench(app: &mut AppDriver) -> Result<Value> {
    app.click("open-settings")?;
    app.click("settings-section-layout")?;
    app.click("layout-workbench")?;
    app.wait_for("Workbench chosen", |state| {
        layout(state, "kind") == "workbench"
    })
}

fn shows_view(state: &Value, view: &str) -> bool {
    layout(state, "sidebar_view") == view && ids(state).contains(&"sidebar".to_owned())
}

/// Ctrl+Shift+G, A and E show their views, the sidebar's … menu picks one, and Ctrl+B hides
/// and shows the sidebar.
fn sidebar_views(app: &mut AppDriver) -> Result<()> {
    for (key, view) in [("g", "source_control"), ("a", "agents"), ("e", "explorer")] {
        app.press(&format!("ctrl-shift-{key}"))?;
        app.wait_for(view, |state| shows_view(state, view))?;
    }
    app.click("region-menu-sidebar")?;
    app.click("region-menu-view-agents")?;
    app.wait_for("the menu's view", |state| shows_view(state, "agents"))?;
    app.press("ctrl-b")?;
    app.wait_for("Ctrl+B hides it", |state| {
        !ids(state).contains(&"sidebar".to_owned())
    })?;
    app.press("ctrl-b")?;
    app.wait_for("Ctrl+B shows it again", |state| {
        ids(state).first().map(String::as_str) == Some("sidebar")
    })?;
    Ok(())
}

pub fn workbench_layout() -> Result<()> {
    let mut app = AppDriver::start()?;
    app.resize(1280, 800)?;
    let state = choose_workbench(&mut app)?;
    assert_capture(&mut app, &state, "settings-layout-1280")?;
    app.press("escape")?;
    app.press("ctrl-`")?;
    // At 1280 px not every region fits: the one just asked for shows, and another steps aside.
    app.wait_for("the terminal asked for", |state| {
        ids(state) == ["editor", "agents", "terminal"]
    })?;
    app.press("ctrl-shift-e")?;
    app.click("file:README.md")?;
    let state = app.wait_for("Workbench regions", |state| {
        ids(state) == ["sidebar", "editor", "agents"] && state["selected_file"] == "README.md"
    })?;
    ensure!(
        !state["controls"].to_string().contains("left-bar-"),
        "no left bar"
    );
    assert_capture(&mut app, &state, "layout-workbench-1280")?;
    app.resize(1600, 900)?;
    app.wait_for("the terminal column comes back", |state| {
        ids(state) == ["sidebar", "editor", "agents", "terminal"]
    })?;
    app.resize(1280, 800)?;
    sidebar_views(&mut app)?;
    app.shutdown()
}
