/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 17:25:38.879590
+ Revised: 	2026/12/23 17:25:38.879590
*/

//! Two projects open at once: an agent that asks in the one left is seen from the other, in every
//! layout and in the dark and the light theme; Ctrl+J goes back to it with its request as it was;
//! and after a restart the project not shown waits, then brings its session back when clicked.

use super::{approve, capture, has, prompt, session, start_the_agent, wait_permission};
use crate::rendered::{
    assertions::assert_sparse_screen,
    driver::{AppDriver, Started, ensure_ended, started_by},
    fixture::LaunchOptions,
    privacy,
    state::control_enabled,
};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{fs, path::PathBuf};

const SECOND: &str = "website";

fn options() -> LaunchOptions {
    LaunchOptions {
        open_project: true,
        agent_program: Some(PathBuf::from(env!("CARGO_BIN_EXE_orin-test-agent"))),
        ..LaunchOptions::default()
    }
}

/// The fixture project open, with a second folder remembered in Recent.
fn start() -> Result<AppDriver> {
    let scratch = privacy::scratch()?;
    let second = scratch.path().join(SECOND);
    fs::create_dir_all(&second)?;
    fs::write(second.join("README.md"), "# Website\n\nA second project.\n")?;
    let settings = json!({"schema_version": 2, "recent_projects": [second]});
    fs::write(scratch.path().join("settings.json"), settings.to_string())?;
    AppDriver::start_in(scratch, options())
}

fn says(state: &Value, project: usize) -> &str {
    state["open_projects"][project]["state"]
        .as_str()
        .unwrap_or_default()
}

fn shown(state: &Value, project: usize) -> bool {
    state["open_projects"][project]["shown"] == true
}

fn sessions(state: &Value) -> usize {
    state["agent_sessions"].as_array().map_or(0, Vec::len)
}

pub fn agents_go_on_in_a_project_not_shown() -> Result<()> {
    for theme in ["dark", "light"] {
        let mut app = start()?;
        app.resize(1280, 800)?;
        if theme == "light" {
            app.title_bar().open_settings()?;
            app.settings().choose_theme("light")?;
            app.settings().close()?;
        }
        leave_an_agent_asking(&mut app)?;
        seen_in_every_layout(&mut app, theme)?;
        answered_after_going_back(&mut app)?;
        // The project not shown has an agent and a shell too, and a quit ends both.
        let started = started_by(app.child_id())?;
        ensure!(started.len() >= 4, "two agents and two shells: {started:?}");
        let mut app = app.restart_as(options())?;
        ensure_ended(&started).context("after quitting")?;
        let started = the_other_waits_for_a_click(&mut app)?;
        closing_ends_what_it_started(&mut app, &started)?;
        app.shutdown()?;
    }
    Ok(())
}

/// The first project's agent asks, the second is opened, and an agent answers there.
fn leave_an_agent_asking(app: &mut AppDriver) -> Result<()> {
    start_the_agent(app)?;
    prompt(app, "Please update the main program.")?;
    wait_permission(app)?;
    open_the_second(app)?;
    let state = app.wait_for("the second project, the first asking", |state| {
        shown(state, 1) && says(state, 0) == "Needs you" && has(state, "start-orin")
    })?;
    ensure!(
        sessions(&state) == 0,
        "the first's session isn't listed here"
    );
    start_the_agent(app)?;
    prompt(app, "Report your progress.")?;
    app.wait_for("the report", |state| {
        session(state).is_some_and(|agent| {
            agent["status"] == "Ready" && agent["messages"].to_string().contains("## Summary")
        })
    })?;
    Ok(())
}

fn open_the_second(app: &mut AppDriver) -> Result<()> {
    let state = app.title_bar().open_project_menu()?;
    // The folder shown comes first, greyed out.
    let entry = "project-menu-recent-1";
    ensure!(control_enabled(&state, entry) == Some(true));
    app.click(entry)
}

fn choose_layout(app: &mut AppDriver, layout: &str, drawn: &str) -> Result<Value> {
    app.click("open-settings")?;
    app.click("settings-section-layout")?;
    app.click(&format!("layout-{layout}"))?;
    app.press("escape")?;
    app.wait_for("the projects in the layout", |state| has(state, drawn))
}

fn seen_in_every_layout(app: &mut AppDriver, theme: &str) -> Result<()> {
    let state = app.wait_for("both rows", |state| {
        has(state, "project-row-0") && has(state, "project-row-1")
    })?;
    capture(app, &state, &format!("projects-list-{theme}-1280"))?;
    let state = choose_layout(app, "mission", "project-tab-1")?;
    let name = format!("projects-mission-{theme}-1280");
    assert_sparse_screen(app, &state, &name)?;
    let state = choose_layout(app, "workbench", "project-tab-1")?;
    capture(app, &state, &format!("projects-workbench-{theme}-1280"))?;
    // Nothing is cut off or crowded in the narrow window either.
    app.resize(1000, 680)?;
    let state = app.wait_for("the tabs, narrow", |state| has(state, "project-tab-1"))?;
    capture(app, &state, &format!("projects-workbench-{theme}-1000"))?;
    let state = choose_layout(app, "supervisor", "project-row-1")?;
    capture(app, &state, &format!("projects-list-{theme}-1000"))?;
    app.resize(1280, 800)?;
    Ok(())
}

/// Ctrl+J shows the project that asks, its request as it was; allowed, the agent goes on.
fn answered_after_going_back(app: &mut AppDriver) -> Result<()> {
    app.press("ctrl-j")?;
    let state = wait_permission(app)?;
    ensure!(shown(&state, 0) && sessions(&state) == 1);
    ensure!(
        says(&state, 1) == "Ready",
        "the second's agent is still open"
    );
    approve(app)?;
    app.wait_for("the first agent done", |state| {
        session(state).is_some_and(|agent| agent["status"] == "Ready")
    })?;
    Ok(())
}

/// Returns the processes started once the second project was shown: its agent and its shell.
fn the_other_waits_for_a_click(app: &mut AppDriver) -> Result<Vec<Started>> {
    app.wait_for("the first back, the second not started", |state| {
        shown(state, 0)
            && session(state).is_some_and(|agent| agent["status"] == "Ready")
            && state["terminal"]["running"] == true
            && says(state, 1) == "Not started"
    })?;
    let before = started_by(app.child_id())?;
    app.click("project-row-1")?;
    app.wait_for("the second's session back", |state| {
        shown(state, 1)
            && state["terminal"]["running"] == true
            && session(state).is_some_and(|agent| {
                agent["messages"]
                    .to_string()
                    .contains("Earlier answer two.")
            })
    })?;
    let mut started = started_by(app.child_id())?;
    started.retain(|process| !before.contains(process));
    ensure!(started.len() >= 2, "an agent and a shell: {started:?}");
    Ok(started)
}

/// Closed from its row, the project shown gives way to its neighbour, and what it had `started`
/// ends while the neighbour's agent goes on.
fn closing_ends_what_it_started(app: &mut AppDriver, started: &[Started]) -> Result<()> {
    app.click("close-project-1")?;
    app.wait_for("its neighbour shown, alone and so not listed", |state| {
        state["open_projects"].as_array().is_some_and(Vec::is_empty)
            && session(state).is_some_and(|agent| agent["status"] == "Ready")
            && !has(state, "project-row-0")
    })?;
    ensure_ended(started).context("after closing its project")
}
