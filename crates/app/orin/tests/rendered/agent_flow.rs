// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 17:45:42.007815
//+ Revised: 	2026/11/24 07:46:31.759164
// -----------------------------------------------------------------------------

//! Scenarios of an agent session in the window: starting one, its turn, its changes and the list.
//! The agent is the offline fixture, so no model or account is used.

use super::driver::AppDriver;
use anyhow::{Context, Result, ensure};
use serde_json::Value;

mod changes;
mod grouping;
mod list;
mod mission;
mod picker;
mod turn;
pub use changes::{
    each_agent_has_its_own_changes, open_edits_a_changed_file, review_changes,
    shortcuts_switch_between_changes_and_files,
};
pub use grouping::{agents_grouped, an_answered_agent_moves_back, shortcuts_select_rows_as_listed};
pub use list::agent_list;
pub(crate) use list::start_another;
pub use mission::mission_control;
pub use picker::*;
pub use turn::run;

pub(crate) fn session(state: &Value) -> Option<&Value> {
    state["agent_sessions"].as_array()?.first()
}

/// The empty column's own launch button starts the agent, like the one in the header.
pub(super) fn start_the_agent(app: &mut AppDriver) -> Result<()> {
    let state = app.wait_for("agent launchers", |state| has(state, "start-claude"))?;
    ensure!(
        enabled(&state, "start-claude") == Some(true),
        "the installed agent's launch button is disabled"
    );
    ensure!(
        !has(&state, "agent-send") && !has(&state, "agent-cancel"),
        "there is no message box before a session starts"
    );
    app.click("start-claude")?;
    let state = app.wait_for("offline ACP fixture ready", |state| {
        session(state).is_some_and(|agent| agent["status"] == "Ready") && has(state, "agent-send")
    })?;
    ensure!(
        !has(&state, "start-claude"),
        "the launchers leave once a session is open"
    );
    // An idle agent offers Send (disabled until there is text) and nothing to stop.
    ensure!(
        enabled(&state, "agent-send") == Some(false) && !has(&state, "agent-cancel"),
        "an idle agent shows a disabled Send and no Stop"
    );
    Ok(())
}

pub(crate) fn prompt(app: &mut AppDriver, text: &str) -> Result<()> {
    app.click("agent-prompt")?;
    app.window.type_text(text)?;
    // Typed characters arrive as window messages, apart from driver requests: wait until the
    // app has taken them in and enabled Send.
    app.wait_for("typed prompt", |state| {
        state["controls"].as_array().is_some_and(|controls| {
            controls
                .iter()
                .any(|control| control["id"] == "agent-send" && control["enabled"] == true)
        })
    })?;
    app.click("agent-send")
}

pub(crate) fn wait_permission(app: &mut AppDriver) -> Result<Value> {
    app.wait_for("streamed ACP permission request", |state| {
        session(state).is_some_and(|agent| {
            agent["status"] == "WaitingPermission"
                && agent["pending_permissions"]
                    .as_array()
                    .is_some_and(|requests| !requests.is_empty())
                && agent["messages"]
                    .to_string()
                    .contains("I can update src/main.rs.")
        })
    })
}

pub(crate) fn approve(app: &mut AppDriver) -> Result<()> {
    let state = app.state()?;
    let control = state["controls"]
        .as_array()
        .context("missing permission controls")?
        .iter()
        .filter_map(|control| control["id"].as_str())
        .find(|id| id.contains("permission") && id.ends_with("allow-once"))
        .context("the actual permission approval button was not rendered")?
        .to_owned();
    app.click(&control)
}

pub(super) fn enabled(state: &Value, id: &str) -> Option<bool> {
    state["controls"]
        .as_array()?
        .iter()
        .find(|control| control["id"] == id)?["enabled"]
        .as_bool()
}

pub(super) fn capture(app: &mut AppDriver, state: &Value, name: &str) -> Result<()> {
    super::assertions::assert_screen(app, state, name)
}
