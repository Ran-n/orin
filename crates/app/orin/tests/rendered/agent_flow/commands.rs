// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 05:41:51.104036
//+ Revised: 	2026/11/30 05:41:51.104036
// -----------------------------------------------------------------------------

//! The agent's slash commands in the message box: `/` opens the menu of the fixture's three
//! commands, typing filters it, and Enter puts the command in the box with its input hint; in the
//! dark and the light theme.

use super::{capture, has, session, start_the_agent};
use crate::rendered::driver::AppDriver;
use anyhow::{Context, Result, ensure};
use serde_json::Value;

pub fn slash_commands_menu() -> Result<()> {
    for theme in ["dark", "light"] {
        let mut app = AppDriver::start_with_agent()?;
        app.resize(1280, 800)?;
        if theme == "light" {
            app.title_bar().open_settings()?;
            app.settings().choose_theme("light")?;
            app.settings().close()?;
        }
        start_the_agent(&mut app)?;
        whole_menu(&mut app, theme)?;
        filtered_and_picked(&mut app, theme)?;
        app.shutdown()?;
    }
    Ok(())
}

/// The ids of the command rows on screen.
fn rows(state: &Value) -> Vec<String> {
    let Some(controls) = state["controls"].as_array() else {
        return Vec::new();
    };
    controls
        .iter()
        .filter_map(|control| control["id"].as_str())
        .filter(|id| id.starts_with("agent-command-"))
        .map(str::to_owned)
        .collect()
}

fn whole_menu(app: &mut AppDriver, theme: &str) -> Result<()> {
    let state = app.wait_for("the fixture's commands", |state| {
        session(state)
            .is_some_and(|agent| agent["commands"].as_array().is_some_and(|c| c.len() == 3))
            && has(state, "agent-commands")
    })?;
    ensure!(rows(&state).is_empty(), "the menu is closed before `/`");
    app.click("agent-prompt")?;
    app.window.type_text("/")?;
    let state = app.wait_for("the menu on /", |state| rows(state).len() == 3)?;
    capture(app, &state, &format!("agent-commands-{theme}-1280"))
}

fn filtered_and_picked(app: &mut AppDriver, theme: &str) -> Result<()> {
    app.window.type_text("re")?;
    let state = app.wait_for("the menu on /re", |state| rows(state).len() == 1)?;
    ensure!(
        rows(&state) == ["agent-command-0"],
        "only review matches /re"
    );
    capture(
        app,
        &state,
        &format!("agent-commands-filtered-{theme}-1280"),
    )?;
    app.window.enter()?;
    let state = app.wait_for("the picked command", |state| rows(state).is_empty())?;
    let agent = session(&state).context("missing ACP session")?;
    ensure!(
        agent["messages"].as_array().is_some_and(Vec::is_empty),
        "Enter picked the command and sent nothing"
    );
    app.window.enter()?;
    app.wait_for("the command ran", |state| {
        session(state).is_some_and(|agent| agent["messages"].to_string().contains("Ran /review"))
    })?;
    Ok(())
}
