/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:58:21.368597
+ Revised: 	2026/12/27 03:58:21.368597
*/

//! The agents in Galician: a session asking for permission, the menus over it, the other layouts,
//! and a chat's own window. What the agent itself writes stays as it wrote it.

use super::{DARK_AND_LIGHT, appearance_in, assert_fits};
use crate::rendered::{
    agent_flow::{prompt, session, start_another, wait_permission},
    driver::AppDriver,
    pages::chat::{chat_session, drawn},
    pixels, snapshots,
    state::has_control,
};
use anyhow::{Context, Result, ensure};
use serde_json::Value;

/// The regions in `theme` and in Galician, with an agent started.
fn with_an_agent(theme: &str) -> Result<AppDriver> {
    let mut app = AppDriver::start_with_agent()?;
    appearance_in(&mut app, theme)?;
    app.settings().choose_language("gl")?;
    app.settings().close()?;
    app.click("start-orin")?;
    app.wait_for("the agent ready", |state| {
        session(state).is_some_and(|agent| agent["status"] == "Ready")
    })?;
    Ok(app)
}

/// Clicks `button` and checks the menu it opens, which has `control`; Escape closes it again.
fn assert_menu_fits(
    app: &mut AppDriver,
    (button, control): (&str, &str),
    name: &str,
    theme: &str,
) -> Result<()> {
    app.click(button)?;
    let state = app.wait_for(name, |state| has_control(state, control))?;
    assert_fits(app, &state, name, theme)?;
    app.click(button)?;
    app.wait_for("the menu closed", |state| !has_control(state, control))?;
    Ok(())
}

/// An agent before and while it asks for permission, and the title bar's menus.
pub fn the_agents_are_in_galician() -> Result<()> {
    for theme in DARK_AND_LIGHT {
        let mut app = with_an_agent(theme)?;
        let account = ("open-accounts", "account-menu-manage");
        assert_menu_fits(&mut app, account, "account-menu", theme)?;
        let project = ("project-menu-button", "project-menu-close");
        assert_menu_fits(&mut app, project, "project-menu", theme)?;
        prompt(&mut app, "Please update the main program.")?;
        let state = wait_permission(&mut app)?;
        assert_fits(&mut app, &state, "agent-permission", theme)?;
        app.shutdown()?;
    }
    Ok(())
}

fn choose_layout(app: &mut AppDriver, kind: &str) -> Result<Value> {
    app.title_bar().open_settings()?;
    app.settings().section("layout")?;
    app.click(&format!("layout-{kind}"))?;
    app.settings().close()?;
    app.wait_for("the layout", |state| state["layout"]["kind"] == kind)
}

/// Workbench, and Mission control with two agents, one asking.
pub fn the_layouts_are_in_galician() -> Result<()> {
    for theme in DARK_AND_LIGHT {
        let mut app = with_an_agent(theme)?;
        start_another(&mut app)?;
        app.wait_for("the second agent ready", |state| {
            state["agent_sessions"][1]["status"] == "Ready" && state["active_agent"] == 1
        })?;
        prompt(&mut app, "Please update the main program.")?;
        app.wait_for("the second agent asks", |state| {
            state["agent_sessions"][1]["status"] == "WaitingPermission"
        })?;
        let state = choose_layout(&mut app, "workbench")?;
        assert_fits(&mut app, &state, "layout-workbench", theme)?;
        choose_layout(&mut app, "mission")?;
        let state = app.wait_for("both tiles", |state| {
            has_control(state, "agent-tile-0") && has_control(state, "agent-tile-1")
        })?;
        assert_fits(&mut app, &state, "layout-mission", theme)?;
        app.shutdown()?;
    }
    Ok(())
}

/// A chat already open changes with the main window's choice, and says its request in Galician.
pub fn a_chat_is_in_galician() -> Result<()> {
    let mut app = AppDriver::start_with_agent()?;
    let chat = app.open_chat()?;
    let before = chat.window.capture_settled()?;
    appearance_in(&mut app, "dark")?;
    app.settings().choose_language("gl")?;
    let after = chat.window.capture_settled()?;
    ensure!(
        before != after,
        "the chat's window still shows the old language"
    );
    chat.send(&mut app, "How do I parse JSON in Rust?")?;
    let state = app.wait_for("the chat asking", |state| {
        chat.find(state)
            .and_then(|entry| chat_session(state, entry))
            .is_some_and(|agent| agent["status"] == "WaitingPermission")
    })?;
    let entry = chat.find(&state).context("the chat window")?;
    ensure!(drawn(entry, "agent-option-chip-model"), "{entry}");
    let capture = chat.window.capture_settled()?;
    let (entry, _) = chat.state(&mut app)?;
    pixels::assert_visible_controls(&capture, &entry)?;
    snapshots::assert_snapshot("galician-chat-window", &capture)?;
    app.shutdown()
}
