/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:49.927945
+ Revised: 	2026/12/24 16:59:16.527523
*/

//! Clicking through the review's Files tab, and typing in the terminal.

use super::{assertions::*, driver::AppDriver, pages::viewer::View, pixels, snapshots, state::*};
use anyhow::{Result, ensure};

/// The fixture's `src/main.rs` before and after its unstaged change, as Git shows them.
const UNSTAGED_DIFF: [&str; 2] = ["-    println!(\"before\")", "+    println!(\"after\")"];

/// The staged `src/main.rs`, all new to Git.
const STAGED_DIFF: [&str; 2] = ["+fn main()", "+    println!(\"before\")"];

/// Clicking a file in Files opens it, its view cycles through its real unstaged and staged Git
/// diffs and back, and the source is highlighted with its language, as reviewed at `viewport`.
pub fn a_clicked_file_cycles_its_diff_views_at((width, height): Viewport) -> Result<()> {
    let mut app = AppDriver::start()?;
    app.resize(width, height)?;
    let state = app.explorer().open("src/main.rs")?;
    ensure!(
        state["viewer_mode"] == View::File.name(),
        "file selection must show file contents"
    );
    app.viewer().show(View::Unstaged)?;
    app.viewer().wait_for_text(&UNSTAGED_DIFF)?;
    app.viewer().show(View::Staged)?;
    app.viewer().wait_for_text(&STAGED_DIFF)?;
    app.viewer().show(View::File)?;
    let state = app.viewer().wait_highlighted("src/main.rs", "after")?;
    assert_screen(&mut app, &state, &format!("source-{width}"))?;
    app.shutdown()
}

/// The tab's close button closes the file, like closing a VS Code editor tab.
pub fn the_editor_tab_closes_the_file() -> Result<()> {
    let mut app = AppDriver::start()?;
    app.resize(WIDE.0, WIDE.1)?;
    app.explorer().open("src/main.rs")?;
    app.viewer().wait_highlighted("src/main.rs", "after")?;
    let state = app.viewer().close_tab("src/main.rs")?;
    // No language without an open file.
    assert_control_absent(&state, "status-language")?;
    app.shutdown()
}

/// Clears the screen, so the picture shows no version or folder, then writes the words looked for.
const CLEAN_COMMAND: &str = if cfg!(windows) {
    "prompt $G & cls & echo ORIN_TERMINAL_NATIVE_OK"
} else {
    "clear; echo ORIN_TERMINAL_NATIVE_OK"
};

pub fn terminal_native_input_runs_a_command_and_stop_ends_the_shell() -> Result<()> {
    let mut app = AppDriver::start()?;
    for (width, height) in VIEWPORTS {
        app.resize(width, height)?;
        // The terminal is closed by default; the status bar's item opens it.
        if app.state()?["layout"]["terminal_open"] != true {
            app.click("status-terminal")?;
        }
        // The shell starts by itself with the project; after a stop it is started again by hand.
        if app.state()?["terminal"]["running"] != true {
            app.click("terminal-start")?;
        }
        app.wait_for("shell start", |state| state["terminal"]["running"] == true)?;
        app.click("terminal-input")?;
        app.window.type_text(CLEAN_COMMAND)?;
        app.window.enter()?;
        app.wait_for("command output beside the files' Git status", |state| {
            state["git"]["branch"].is_string()
                && state["terminal"]["output"].as_str().is_some_and(|output| {
                    output
                        .lines()
                        .any(|line| line.trim() == "ORIN_TERMINAL_NATIVE_OK")
                })
        })?;
        let capture = app.capture_settled()?;
        pixels::assert_real_pixels(&capture)?;
        pixels::assert_visible_controls(&capture, &app.state()?)?;
        snapshots::assert_snapshot(&format!("terminal-{width}"), &capture)?;
        app.click("terminal-stop")?;
        app.wait_for("shell stop", |state| state["terminal"]["running"] == false)?;
    }
    app.shutdown()?;
    app.assert_log_file_keeps_private(&["ORIN_TERMINAL_NATIVE_OK"])
}
