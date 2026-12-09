// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 05:41:51.204834
//+ Revised: 	2026/11/30 05:41:51.204834
// -----------------------------------------------------------------------------

//! `@` mentions in the message box: the fixture project's files narrow as the user types, Git's
//! ignored build output is left out until Settings › Agents says otherwise, and the choice is
//! remembered; the open file and its selected lines go with a message, and Alt+K and a Files
//! row's right-click menu mention them; in the dark and the light theme.

use super::{capture, has, start_the_agent};
use crate::rendered::driver::AppDriver;
use anyhow::{Result, ensure};
use serde_json::Value;

/// The ignored build output of the fixture project.
const IGNORED: &str = "agent-mention-0";

pub fn mentions_menu_and_setting() -> Result<()> {
    for theme in ["dark", "light"] {
        let mut app = AppDriver::start_with_agent()?;
        app.resize(1280, 800)?;
        if theme == "light" {
            app.title_bar().open_settings()?;
            app.settings().choose_theme("light")?;
            app.settings().close()?;
        }
        start_the_agent(&mut app)?;
        menu_narrows(&mut app, theme)?;
        setting_lists_ignored_files(&mut app, theme)?;
        app.shutdown()?;
        let saved = app.saved_settings()?;
        ensure!(
            saved["agent_chat"]["mentions_leave_out_ignored"] == false,
            "Settings › Agents was not remembered: {}",
            saved["agent_chat"]
        );
    }
    Ok(())
}

/// The ids of the mention rows on screen.
fn rows(state: &Value) -> usize {
    state["controls"].as_array().map_or(0, |controls| {
        controls
            .iter()
            .filter_map(|control| control["id"].as_str())
            .filter(|id| id.starts_with("agent-mention-"))
            .count()
    })
}

/// `@` lists the project; `@main` narrows it to the one file.
fn menu_narrows(app: &mut AppDriver, theme: &str) -> Result<()> {
    app.click("agent-prompt")?;
    app.window.type_text("Read @")?;
    app.wait_for("the project's files", |state| rows(state) > 3)?;
    app.window.type_text("main")?;
    let state = app.wait_for("the menu on @main", |state| rows(state) == 1)?;
    capture(app, &state, &format!("agent-mentions-{theme}-1280"))?;
    // Nothing named like the ignored `target/debug/app.bin` is offered while it is left out.
    app.window.type_text(" @app")?;
    app.wait_for("no match for @app", |state| rows(state) == 0)?;
    Ok(())
}

/// Settings › Agents turns the setting off; `@app` then finds the ignored build output.
fn setting_lists_ignored_files(app: &mut AppDriver, theme: &str) -> Result<()> {
    app.title_bar().open_settings()?;
    let state = app.settings().section("agents")?;
    ensure!(
        has(&state, "agents-leave-out-ignored"),
        "the checkbox is listed"
    );
    capture(app, &state, &format!("settings-agents-{theme}-1280"))?;
    app.click("agents-leave-out-ignored")?;
    app.settings().close()?;
    app.click("agent-prompt")?;
    app.press("ctrl-end")?;
    app.window.type_text(" @app")?;
    app.wait_for("the ignored file listed", |state| has(state, IGNORED))?;
    Ok(())
}

/// What the first conversation's message box holds, as the driver reads it.
fn draft(state: &Value) -> &Value {
    &state["agent_drafts"][0]
}

/// The open file goes with a message: README.md open with lines 5–10 selected shows the chip,
/// Alt+K mentions those lines, and the Files row's right-click menu mentions the file; in the
/// dark and the light theme.
pub fn open_file_goes_with_a_message() -> Result<()> {
    for theme in ["dark", "light"] {
        let mut app = AppDriver::start_with_agent()?;
        app.resize(1280, 800)?;
        if theme == "light" {
            app.title_bar().open_settings()?;
            app.settings().choose_theme("light")?;
            app.settings().close()?;
        }
        start_the_agent(&mut app)?;
        select_readme_lines(&mut app, theme)?;
        mention_from_the_files_row(&mut app, theme)?;
        app.shutdown()?;
    }
    Ok(())
}

/// Open README.md, select lines 5–10, see the chip, and mention them with Alt+K.
fn select_readme_lines(app: &mut AppDriver, theme: &str) -> Result<()> {
    app.wait_for("the Files row", |state| has(state, "file:README.md"))?;
    app.click("file:README.md")?;
    app.wait_for("README.md in the editor", |state| {
        state["editor_text"]
            .as_str()
            .is_some_and(|text| text.starts_with("# Fixture"))
    })?;
    app.click("editor-input")?;
    app.press("ctrl-home")?;
    for _ in 0..4 {
        app.press("down")?;
    }
    for _ in 0..6 {
        app.press("shift-down")?;
    }
    let state = app.wait_for("the chip with lines 5–10", |state| {
        draft(state)["context"]["lines"] == "lines 5–10"
    })?;
    ensure!(
        draft(&state)["context"]["name"] == "README.md" && has(&state, "context-chip"),
        "the chip names the open file: {}",
        draft(&state)
    );
    capture(app, &state, &format!("agent-context-{theme}-1280"))?;
    app.press("alt-k")?;
    app.wait_for("Alt+K's mention in the box", |state| {
        draft(state)["text"] == "@README.md#5-10 "
    })?;
    Ok(())
}

/// The Files row's right-click menu offers Mention in agent message, which adds `@README.md `.
fn mention_from_the_files_row(app: &mut AppDriver, theme: &str) -> Result<()> {
    app.right_click("file:README.md")?;
    let state = app.wait_for("the row's menu", |state| has(state, "file-mention"))?;
    capture(app, &state, &format!("file-menu-{theme}-1280"))?;
    app.click("file-mention")?;
    app.wait_for("the menu's mention in the box", |state| {
        draft(state)["text"] == "@README.md#5-10 @README.md "
    })?;
    Ok(())
}
