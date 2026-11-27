// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:49.622459
//+ Revised: 	2026/11/25 19:50:51.334495
// -----------------------------------------------------------------------------

//! Choosing an agent's model, and finding it chosen again on the next start.

use super::*;
use crate::rendered::{
    assertions::{assert_control_absent, assert_controls_drawn},
    pages::agents::session_model,
};

pub(crate) fn current(agent: &Value, option: &str) -> Option<String> {
    agent["config_options"]
        .as_array()?
        .iter()
        .find(|entry| entry["id"] == option)?["current"]
        .as_str()
        .map(str::to_owned)
}

/// Start the agent fixture's project with a Claude session showing its option chips.
fn session_with_options() -> Result<(AppDriver, Value)> {
    let mut app = AppDriver::start_with_agent()?;
    app.resize(1280, 800)?;
    app.click("start-claude")?;
    let state = app.wait_for("session options", |state| {
        session(state).is_some_and(|agent| agent["status"] == "Ready")
            && has(state, "agent-option-chip-model")
    })?;
    Ok((app, state))
}

/// The session shows only its model, effort and mode chips; the model chip opens its menu, as
/// reviewed.
pub fn model_picker() -> Result<()> {
    let (mut app, state) = session_with_options()?;
    assert_controls_drawn(
        &state,
        &["agent-option-chip-effort", "agent-option-chip-mode"],
    )?;
    // Only model, effort, and mode are shown.
    assert_control_absent(&state, "agent-option-chip-fast")?;
    let state = app.agents().open_option("model", "fixture-deep")?;
    capture(&mut app, &state, "agent-model-menu-1280")?;
    app.shutdown()
}

/// A model the agent refuses is reported and not remembered.
pub fn a_refused_model_is_not_remembered() -> Result<()> {
    let (mut app, _) = session_with_options()?;
    app.agents().pick_model("fixture-unavailable")?;
    app.wait_for("refused model", |state| {
        session(state).is_some_and(|agent| {
            agent["error"]
                .as_str()
                .is_some_and(|error| error.contains("not available"))
        })
    })?;
    // Quitting saves what still waits to be saved, so nothing can follow the file read here.
    app.shutdown()?;
    let saved = app.saved_settings()?;
    ensure!(
        saved["agent_options"]["claude"]["model"].is_null(),
        "a refused model must not be remembered"
    );
    Ok(())
}

/// A chosen model is shown on its chip, as reviewed, and remembered.
pub fn a_chosen_model_is_remembered() -> Result<()> {
    let (mut app, _) = session_with_options()?;
    let state = app.agents().choose_model("fixture-deep")?;
    capture(&mut app, &state, "agent-model-chosen-1280")?;
    app.wait_for_saved("remembered model", |saved| {
        saved["agent_options"]["claude"]["model"] == "fixture-deep"
    })?;
    app.shutdown()
}

/// A new session of the same agent, from + New agent, starts with the remembered model.
pub fn a_new_session_starts_with_the_remembered_model() -> Result<()> {
    let (mut app, _) = session_with_options()?;
    app.agents().choose_model("fixture-deep")?;
    app.wait_for_saved("remembered model", |saved| {
        saved["agent_options"]["claude"]["model"] == "fixture-deep"
    })?;
    app.agents().start_another()?;
    app.wait_for("second session uses the remembered model", |state| {
        session_model(state, 1).as_deref() == Some("fixture-deep")
    })?;
    app.shutdown()
}

pub(crate) fn has(state: &Value, id: &str) -> bool {
    state["controls"]
        .as_array()
        .is_some_and(|controls| controls.iter().any(|control| control["id"] == id))
}
