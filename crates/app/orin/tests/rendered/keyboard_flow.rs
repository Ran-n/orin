// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 01:04:22.564562
//+ Revised: 	2026/11/23 16:00:46.845485
// -----------------------------------------------------------------------------

//! Settings › Keyboard in the real window: Show All agents remapped to Ctrl+Alt+A runs from the
//! new key in Mission control and no longer from the old one, survives a restart, and Reset puts
//! Ctrl+Shift+A back.

use super::{driver::AppDriver, pixels, snapshots, state::*};
use anyhow::{Result, ensure};
use serde_json::Value;

const ROW: &str = "key-show_all_agents";
const RESET: &str = "key-reset-show_all_agents";

fn showing_agent(state: &Value) -> bool {
    state["layout"]["showing_agent"] == true
}

fn saved_keys(saved: &Value) -> &Value {
    &saved["keymap"]["overrides"]["show_all_agents"]
}

fn open_keyboard(app: &mut AppDriver) -> Result<Value> {
    app.click("open-settings")?;
    app.wait_for("settings page", |state| !state["settings_page"].is_null())?;
    app.click("settings-section-keyboard")?;
    app.wait_for("keyboard section", |state| {
        state["settings_page"] == "keyboard"
    })
}

/// Record Ctrl+Alt+A for Show All agents, as a person clicking the row and pressing it would.
fn remap(app: &mut AppDriver) -> Result<()> {
    let state = open_keyboard(app)?;
    let capture = app.capture_settled()?;
    pixels::assert_real_pixels(&capture)?;
    pixels::assert_visible_controls(&capture, &state)?;
    snapshots::assert_snapshot("settings-keyboard-1280", &capture)?;
    ensure!(
        !has_control(&state, RESET),
        "an unchanged shortcut offers Reset"
    );
    app.click(ROW)?;
    app.press("ctrl-alt-a")?;
    app.wait_for("Reset offered", |state| has_control(state, RESET))?;
    app.wait_for_saved("the new key", |saved| saved_keys(saved)[0] == "ctrl-alt-a")?;
    Ok(())
}

/// In Mission control with an agent's tab open, the old key does nothing and the new one shows
/// every agent.
fn new_key_shows_all_agents(app: &mut AppDriver) -> Result<()> {
    app.click("settings-section-layout")?;
    app.click("layout-mission")?;
    app.press("escape")?;
    app.wait_for("Mission control", |state| {
        state["layout"]["kind"] == "mission"
    })?;
    app.click("start-claude")?;
    app.wait_for("the agent's tab", showing_agent)?;
    app.press("ctrl-shift-a")?;
    let state = app.state()?;
    ensure!(showing_agent(&state), "the old key still shows All agents");
    app.press("ctrl-alt-a")?;
    app.wait_for("All agents from the new key", |state| !showing_agent(state))?;
    Ok(())
}

pub fn shortcuts_are_remapped_remembered_and_reset() -> Result<()> {
    let mut app = AppDriver::start_with_agent()?;
    app.resize(1280, 800)?;
    remap(&mut app)?;
    new_key_shows_all_agents(&mut app)?;
    app.shutdown()?;
    let saved = app.saved_settings()?;
    ensure!(
        saved_keys(&saved)[0] == "ctrl-alt-a",
        "the new key was not remembered: {saved}"
    );

    let mut app = AppDriver::restart_with(&saved)?;
    let state = open_keyboard(&mut app)?;
    ensure!(
        has_control(&state, RESET),
        "the new key was not restored on restart"
    );
    app.click(RESET)?;
    app.wait_for("Reset gone", |state| !has_control(state, RESET))?;
    app.wait_for_saved("the default back", |saved| saved_keys(saved).is_null())?;
    app.shutdown()
}
