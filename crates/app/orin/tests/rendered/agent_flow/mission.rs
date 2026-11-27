// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 17:28:12.712776
//+ Revised: 	2026/11/26 10:09:42.936911
// -----------------------------------------------------------------------------

//! Mission control with two fixture agents, one asking permission: its tile comes first with the
//! warning border; allowing from the tile lets the agent go on; clicking the other tile opens its
//! tab; Ctrl+Shift+A returns to All agents; Ctrl+1 opens the first listed agent's tab. The grid
//! has four columns at 1440 px and three at 1000 px.

use super::{capture, list::start_another, prompt};
use crate::rendered::driver::AppDriver;
use anyhow::{Context, Result, ensure};
use serde_json::Value;

fn status(state: &Value, index: usize) -> &Value {
    &state["agent_sessions"][index]["status"]
}

fn control<'a>(state: &'a Value, id: &str) -> Option<&'a Value> {
    state["controls"]
        .as_array()?
        .iter()
        .find(|control| control["id"] == id)
}

fn number(state: &Value, id: &str, field: &str) -> Option<f64> {
    control(state, id)?[field].as_f64()
}

fn showing_agent(state: &Value) -> bool {
    state["layout"]["showing_agent"] == true
}

/// Two agents, the second waiting on a permission, in Supervisor where the composer is at hand.
fn two_agents_one_asking(app: &mut AppDriver) -> Result<()> {
    app.click("start-claude")?;
    app.wait_for("first session ready", |state| status(state, 0) == "Ready")?;
    start_another(app)?;
    app.wait_for("second session ready", |state| {
        status(state, 1) == "Ready" && state["active_agent"] == 1
    })?;
    prompt(app, "Please update the main program.")?;
    app.wait_for("the second agent asks", |state| {
        status(state, 1) == "WaitingPermission"
    })?;
    Ok(())
}

fn choose_mission_control(app: &mut AppDriver) -> Result<Value> {
    app.click("open-settings")?;
    app.click("settings-section-layout")?;
    app.click("layout-mission")?;
    app.press("escape")?;
    app.wait_for("All agents with both tiles", |state| {
        state["layout"]["kind"] == "mission"
            && !showing_agent(state)
            && control(state, "agent-tile-0").is_some()
            && control(state, "agent-tile-1").is_some()
    })
}

/// Allow the request from the tile's own buttons.
fn allow_from_the_tile(app: &mut AppDriver, state: &Value) -> Result<()> {
    let allow = state["controls"]
        .as_array()
        .context("no controls")?
        .iter()
        .filter_map(|control| control["id"].as_str())
        .find(|id| id.starts_with("tile-1-permission-") && id.ends_with("allow-once"))
        .context("the tile shows no Allow button")?
        .to_owned();
    app.click(&allow)?;
    app.wait_for("the agent went on", |state| {
        status(state, 1) != "WaitingPermission"
    })?;
    Ok(())
}

/// Tiles a quarter of the grid wide at 1440 px and a third at 1000 px.
fn columns_follow_the_width(app: &mut AppDriver) -> Result<()> {
    for (width, columns) in [(1440, 4.0), (1000, 3.0)] {
        app.resize(width, 800)?;
        let state = app.wait_for("the grid at the new width", |state| {
            number(state, "region-tiles", "width").is_some_and(|grid| {
                number(state, "agent-tile-0", "width")
                    .is_some_and(|tile| (grid / tile - columns).abs() < 0.35)
            })
        })?;
        if width == 1000 {
            capture(app, &state, "layout-mission-1000")?;
        }
    }
    Ok(())
}

pub fn mission_control() -> Result<()> {
    let mut app = AppDriver::start_with_agent()?;
    app.resize(1280, 800)?;
    two_agents_one_asking(&mut app)?;
    let state = choose_mission_control(&mut app)?;
    let left = |id| number(&state, id, "x").with_context(|| format!("{id} is drawn"));
    ensure!(
        left("agent-tile-1")? < left("agent-tile-0")?,
        "the agent that needs you comes first"
    );
    capture(&mut app, &state, "layout-mission-1280")?;
    allow_from_the_tile(&mut app, &state)?;
    app.click("agent-tile-0")?;
    app.wait_for("the first agent's tab", |state| {
        showing_agent(state)
            && state["active_agent"] == 0
            && control(state, "mission-tab-0").is_some()
            && control(state, "agent-prompt").is_some()
    })?;
    app.press("ctrl-shift-a")?;
    app.wait_for("All agents again", |state| !showing_agent(state))?;
    app.press("ctrl-1")?;
    app.wait_for("Ctrl+1 opens a tab", showing_agent)?;
    app.press("ctrl-shift-a")?;
    app.wait_for("All agents again", |state| !showing_agent(state))?;
    columns_follow_the_width(&mut app)?;
    app.shutdown()
}
