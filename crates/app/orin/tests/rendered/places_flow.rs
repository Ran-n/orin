// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:44.174839
//+ Revised: 	2026/11/24 11:25:44.174839
// -----------------------------------------------------------------------------

//! Where the open file and the Files tree are scrolled, across a restart.

use super::{driver::AppDriver, layout_flow::choose_workbench, state::WIDE};
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::fs;

/// Enough files that the tree scrolls, and lines that the file does.
const FILES: usize = 120;
const LINES: usize = 600;
/// Opened and scrolled: first among the project's files, so it is on screen at the start.
const LONG_FILE: &str = "0-long.txt";

fn fill_project(app: &AppDriver) -> Result<()> {
    fs::write(
        app.fixture_file(LONG_FILE),
        "a line of text
"
        .repeat(LINES),
    )?;
    for number in 0..FILES {
        fs::write(
            app.fixture_file(&format!("z{number:03}.txt")),
            "text
",
        )?;
    }
    Ok(())
}

/// The files of the tree on screen, as their names sort.
fn files_shown(state: &Value) -> Vec<String> {
    let controls = state["controls"].as_array().into_iter().flatten();
    let ids = controls.filter_map(|control| control["id"].as_str());
    let files = ids.filter_map(|id| id.strip_prefix("file:z"));
    files.map(str::to_owned).collect()
}

fn scroll_the_file(app: &mut AppDriver) -> Result<u64> {
    app.click(&format!("file:{LONG_FILE}"))?;
    app.wait_for("the file is drawn", |state| state["editor_first_line"] == 0)?;
    app.scroll_below("editor-input", 0., -10)?;
    let state = app.wait_for("the file scrolled", |state| {
        state["editor_first_line"].as_u64() > Some(5)
    })?;
    state["editor_first_line"].as_u64().context("a line")
}

/// The first file shown once the tree is scrolled.
fn scroll_the_tree(app: &mut AppDriver) -> Result<String> {
    app.scroll_below(&format!("file:{LONG_FILE}"), 60., -10)?;
    let state = app.wait_for("the tree scrolled", |state| {
        files_shown(state).len() > 5 && files_shown(state)[0] != "000.txt"
    })?;
    Ok(files_shown(&state).swap_remove(0))
}

/// Scroll both, restart, and find both where they were.
fn both_come_back(mut app: AppDriver) -> Result<AppDriver> {
    app.wait_for("the files are listed", |state| {
        !files_shown(state).is_empty()
    })?;
    let line = scroll_the_file(&mut app)?;
    let first = scroll_the_tree(&mut app)?;

    let mut app = app.restart()?;

    let state = app.wait_for("the file and the tree are drawn", |state| {
        !files_shown(state).is_empty() && state["editor_first_line"].is_u64()
    })?;
    ensure!(
        state["editor_first_line"] == line,
        "the file is at line {}, not {line}",
        state["editor_first_line"]
    );
    let shown = files_shown(&state).swap_remove(0);
    ensure!(shown == first, "the tree starts at {shown}, not {first}");
    Ok(app)
}

pub fn a_restart_keeps_where_the_file_and_the_tree_are_scrolled() -> Result<()> {
    let mut app = AppDriver::start()?;
    app.resize(WIDE.0, WIDE.1)?;
    fill_project(&app)?;
    let mut app = both_come_back(app)?;
    app.shutdown()
}

pub fn a_restart_keeps_the_places_in_workbench() -> Result<()> {
    let mut app = AppDriver::start()?;
    app.resize(WIDE.0, WIDE.1)?;
    fill_project(&app)?;
    choose_workbench(&mut app)?;
    app.press("escape")?;
    app.press("ctrl-shift-e")?;
    let mut app = both_come_back(app)?;
    app.shutdown()
}
