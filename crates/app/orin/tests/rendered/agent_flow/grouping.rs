// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 14:19:29.781064
//+ Revised: 	2026/11/18 20:07:45.839925
// -----------------------------------------------------------------------------

//! Agents grouped by what they need: one asking permission moves to Needs you and the window
//! title counts it; Ctrl+2 and Ctrl+J select rows as listed; answering moves it back.

use super::capture;
use crate::rendered::driver::AppDriver;
use anyhow::{Result, ensure};
use serde_json::Value;

fn status(state: &Value, index: usize) -> &Value {
    &state["agent_sessions"][index]["status"]
}

/// Whether session `first`'s row is drawn above session `second`'s.
fn listed_above(state: &Value, first: usize, second: usize) -> bool {
    let top = |index: usize| {
        state["controls"].as_array().and_then(|controls| {
            controls
                .iter()
                .find(|control| control["id"] == format!("agent-session-{index}"))
                .and_then(|control| control["y"].as_f64())
        })
    };
    matches!((top(first), top(second)), (Some(a), Some(b)) if a < b)
}

fn title(state: &Value) -> &str {
    state["window_title"].as_str().unwrap_or_default()
}

/// Start two Claude sessions, the second selected, asking permission and listed first.
fn second_agent_waiting() -> Result<(AppDriver, Value)> {
    let mut app = AppDriver::start_with_agent()?;
    app.resize(1280, 800)?;
    app.agents().start("claude")?;
    app.agents().start_another()?;
    app.wait_for("second session ready", |state| {
        status(state, 1) == "Ready" && state["active_agent"] == 1
    })?;
    app.agents().prompt("Please update the main program.")?;
    let state = app.wait_for("the second agent needs you", |state| {
        status(state, 1) == "WaitingPermission" && listed_above(state, 1, 0)
    })?;
    Ok((app, state))
}

/// The session asking permission has moved above the first, into Needs you, and the window title
/// counts who waits; as reviewed.
pub fn agents_grouped() -> Result<()> {
    let (mut app, state) = second_agent_waiting()?;
    ensure!(
        title(&state).starts_with("(1) Orin — "),
        "the title counts who waits: {}",
        title(&state)
    );
    capture(&mut app, &state, "agents-grouped-1280")?;
    app.shutdown()
}

/// Listed: session 1 (Needs you), then session 0 (Ready). Ctrl+2 selects the second row, and
/// Ctrl+J goes back to the one that needs you.
pub fn shortcuts_select_rows_as_listed() -> Result<()> {
    let (mut app, _) = second_agent_waiting()?;
    app.press("ctrl-2")?;
    app.wait_for("the second listed row selected", |state| {
        state["active_agent"] == 0
    })?;
    app.press("ctrl-j")?;
    app.wait_for("Ctrl+J back to the one that needs you", |state| {
        state["active_agent"] == 1
    })?;
    app.shutdown()
}

/// Answering moves the session back below the first, the title stops counting, and Ctrl+J has
/// nobody to jump to.
pub fn an_answered_agent_moves_back() -> Result<()> {
    let (mut app, _) = second_agent_waiting()?;
    app.agents().allow_once()?;
    let state = app.wait_for("answered: back below the first", |state| {
        status(state, 1) == "Ready" && listed_above(state, 0, 1)
    })?;
    ensure!(
        !title(&state).starts_with('('),
        "nobody waits any more: {}",
        title(&state)
    );
    app.press("ctrl-j")?;
    ensure!(
        app.state()?["active_agent"] == 1,
        "Ctrl+J moved with nobody waiting"
    );
    app.shutdown()
}
