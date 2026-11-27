// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 16:03:25.954123
//+ Revised: 	2026/11/17 20:25:18.091094
// -----------------------------------------------------------------------------

//! Workbench's conversations: with "Tabs in the editor" the agents column goes, Ctrl+N starts an
//! agent from the Agents view, and its conversation opens as an editor tab; opening a file shows
//! the file again; closing the tab leaves the agent running. Then Workbench in Orin Light.

use super::{assert_capture, shown, workbench::choose_workbench};
use crate::rendered::driver::AppDriver;
use anyhow::{Result, ensure};
use serde_json::Value;

fn ids(state: &Value) -> Vec<String> {
    shown(state).into_iter().map(|(id, ..)| id).collect()
}

fn has(state: &Value, id: &str) -> bool {
    state["controls"]
        .as_array()
        .is_some_and(|controls| controls.iter().any(|control| control["id"] == id))
}

/// Start Claude with Ctrl+N; its conversation opens as the editor's tab.
fn start_in_a_tab(app: &mut AppDriver) -> Result<Value> {
    app.press("ctrl-n")?;
    app.wait_for("the new agent menu", |state| has(state, "new-agent-claude"))?;
    app.click("new-agent-claude")?;
    app.wait_for("the conversation as an editor tab", |state| {
        state["agent_sessions"][0]["status"] == "Ready"
            && has(state, "conversation-tab-0")
            && has(state, "agent-prompt")
    })
}

pub fn workbench_conversation_tabs() -> Result<()> {
    let mut app = AppDriver::start_with_agent()?;
    app.resize(1280, 800)?;
    choose_workbench(&mut app)?;
    app.click("agents-as-editor-tabs")?;
    app.press("escape")?;
    app.wait_for("no agents column", |state| {
        ids(state) == ["sidebar", "editor"]
    })?;
    let state = start_in_a_tab(&mut app)?;
    assert_capture(&mut app, &state, "layout-workbench-tabs-1280")?;
    app.press("ctrl-shift-e")?;
    app.click("file:README.md")?;
    app.wait_for("the file shows again", |state| {
        state["selected_file"] == "README.md" && !has(state, "agent-prompt")
    })?;
    app.click("conversation-tab-0")?;
    app.wait_for("back to the conversation", |state| {
        has(state, "agent-prompt")
    })?;
    app.click("close-conversation-tab-0")?;
    let state = app.wait_for("the tab closed", |state| !has(state, "conversation-tab-0"))?;
    ensure!(
        state["agent_sessions"][0]["status"] == "Ready",
        "closing the tab stopped the agent"
    );
    light_theme(&mut app)?;
    app.shutdown()
}

/// Workbench in Orin Light, with the agents back as a column.
fn light_theme(app: &mut AppDriver) -> Result<()> {
    app.click("open-settings")?;
    app.click("settings-section-appearance")?;
    app.click("theme-light")?;
    app.click("settings-section-layout")?;
    app.click("agents-as-column")?;
    app.press("escape")?;
    let state = app.wait_for("Orin Light with the column", |state| {
        state["theme"] == "light" && ids(state).contains(&"agents".to_owned())
    })?;
    assert_capture(app, &state, "layout-workbench-light-1280")
}
