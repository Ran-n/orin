// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 16:03:26.025434
//+ Revised: 	2026/11/18 20:07:52.932984
// -----------------------------------------------------------------------------

//! Workbench past its first look: Split down makes two stacked groups and closing the second's
//! last tab removes it; a tab's right-click menu splits right and closes; the agents moved to the far left survive a restart; the terminal at
//! the bottom is a drawer; Supervisor keeps its own regions meanwhile; and a 1000 px window,
//! where a sidebar view asked for sets the agents aside.

use super::{assert_capture, shown};
use crate::rendered::{
    driver::AppDriver,
    state::{control_enabled as enabled, has_control as has},
};
use anyhow::{Result, ensure};
use serde_json::Value;

fn ids(state: &Value) -> Vec<String> {
    shown(state).into_iter().map(|(id, ..)| id).collect()
}

fn layout<'a>(state: &'a Value, key: &str) -> &'a Value {
    &state["layout"][key]
}

/// Two files open, then Split down from the … menu: two stacked groups.
pub(super) fn split_down_and_close(app: &mut AppDriver) -> Result<()> {
    app.click("file:Cargo.toml")?;
    app.click("file:README.md")?;
    app.wait_for("two tabs", |state| layout(state, "editor_tabs")[0] == 2)?;
    app.click("editor-actions")?;
    app.click("editor-split-down")?;
    let state = app.wait_for("two stacked groups", |state| {
        layout(state, "editor_split") == "down"
            && layout(state, "editor_tabs") == &serde_json::json!([1, 1])
    })?;
    assert_capture(app, &state, "layout-workbench-split-1280")?;
    app.click("close-editor-tab-2:README.md")?;
    app.wait_for("the emptied group closed", |state| {
        layout(state, "editor_split").is_null()
    })?;
    Ok(())
}

/// Right-click a tab: Split right makes two groups side by side; the second group's tab menu
/// offers no more splits, and its Close ends the split.
fn tab_menu_splits_and_closes(app: &mut AppDriver) -> Result<()> {
    app.click("file:README.md")?;
    app.wait_for("two tabs again", |state| {
        layout(state, "editor_tabs")[0] == 2
    })?;
    app.right_click("editor-tab:README.md")?;
    app.wait_for("the tab menu", |state| {
        enabled(state, "tab-split-right") == Some(true)
    })?;
    app.click("tab-split-right")?;
    app.wait_for("two groups side by side", |state| {
        layout(state, "editor_split") == "right"
            && layout(state, "editor_tabs") == &serde_json::json!([1, 1])
    })?;
    app.right_click("editor-tab-2:README.md")?;
    let state = app.wait_for("the second group's tab menu", |state| {
        has(state, "tab-close")
    })?;
    ensure!(
        enabled(&state, "tab-split-down") == Some(false),
        "at most two groups: the splits are greyed"
    );
    app.click("tab-close")?;
    app.wait_for("the split closed", |state| {
        layout(state, "editor_split").is_null()
    })?;
    Ok(())
}

/// Drag the agents header past the left edge: agents first, the left bar beside them.
fn agents_to_the_far_left(app: &mut AppDriver) -> Result<()> {
    app.drag("move-agents", -2000.0)?;
    app.wait_for("agents first", |state| {
        layout(state, "order")[0] == "agents"
    })?;
    Ok(())
}

/// Workbench's own regions survive a restart; the terminal at the bottom is a drawer, not a column.
pub fn workbench_editor_and_options() -> Result<()> {
    let mut app = AppDriver::start()?;
    app.resize(1280, 800)?;
    super::workbench::choose_workbench(&mut app)?;
    app.press("escape")?;
    split_down_and_close(&mut app)?;
    tab_menu_splits_and_closes(&mut app)?;
    agents_to_the_far_left(&mut app)?;
    app.shutdown()?;
    let saved = app.wait_for_saved("Workbench order", |saved| {
        saved["layout"]["workbench"]["order"][0] == "agents"
    })?;
    let mut app = AppDriver::restart_with(&saved)?;
    app.resize(1280, 800)?;
    app.wait_for("Workbench as it was", |state| {
        layout(state, "kind") == "workbench"
            && ids(state).first().map(String::as_str) == Some("agents")
    })?;
    app.click("open-settings")?;
    app.click("settings-section-layout")?;
    app.click("terminal-dock-bottom")?;
    app.press("escape")?;
    app.press("ctrl-`")?;
    app.wait_for("the drawer, not a column", |state| {
        layout(state, "terminal_open") == true && !ids(state).contains(&"terminal".to_owned())
    })?;
    supervisor_keeps_its_regions(&mut app)?;
    app.resize(1000, 680)?;
    let state = app.wait_for("1000 px: the editor keeps its minimum", |state| {
        ids(state).contains(&"editor".to_owned())
    })?;
    assert_capture(&mut app, &state, "layout-workbench-1000")?;
    squeezed_view_shows_when_asked(&mut app)?;
    app.shutdown()
}

/// At 1000 px the sidebar view is squeezed out; asking for Explorer shows it and sets the agents
/// aside, and Ctrl+B hides the view and brings the agents back.
fn squeezed_view_shows_when_asked(app: &mut AppDriver) -> Result<()> {
    app.press("ctrl-shift-e")?;
    app.wait_for("Explorer in place of the agents", |state| {
        let shown = ids(state);
        shown.contains(&"sidebar".to_owned()) && !shown.contains(&"agents".to_owned())
    })?;
    app.press("ctrl-b")?;
    app.wait_for("the agents back", |state| {
        let shown = ids(state);
        !shown.contains(&"sidebar".to_owned()) && shown.contains(&"agents".to_owned())
    })?;
    Ok(())
}

/// Switching to Supervisor shows its own regions; back in Workbench, its order is as it was.
fn supervisor_keeps_its_regions(app: &mut AppDriver) -> Result<()> {
    app.click("open-settings")?;
    app.click("settings-section-layout")?;
    app.click("layout-supervisor")?;
    app.press("escape")?;
    app.wait_for("Supervisor's regions", |state| {
        ids(state).first().map(String::as_str) == Some("agents")
            && ids(state).contains(&"conversation".to_owned())
    })?;
    app.click("open-settings")?;
    app.click("settings-section-layout")?;
    app.click("layout-workbench")?;
    app.press("escape")?;
    app.wait_for("Workbench as left", |state| {
        layout(state, "kind") == "workbench" && layout(state, "order")[0] == "agents"
    })?;
    Ok(())
}
