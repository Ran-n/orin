// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 17:34:15.817650
//+ Revised: 	2026/11/24 07:46:32.223495
// -----------------------------------------------------------------------------

//! Scenarios of editing a file: typing, undo, saving, find, and a conflict with the disk.

use std::fs;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use super::{
    assertions::assert_screen, driver::AppDriver, pages::editor::TYPED_HELPER, pixels, snapshots,
};

pub fn run() -> Result<()> {
    for (width, height) in [(1280, 800), (1000, 680)] {
        let mut app = AppDriver::start()?;
        app.resize(width, height)?;
        open_source(&mut app)?;
        let edited = edit_and_undo(&mut app)?;
        editor_action(&mut app, "editor-save")?;
        app.wait_for("saved editor", |state| state["editor_dirty"] == false)?;
        ensure!(
            fs::read_to_string(app.fixture_file("src/main.rs"))? == edited,
            "Save wrote different content"
        );
        external_conflict(&mut app, width)?;
        app.shutdown()?;
    }
    Ok(())
}

fn open_source(app: &mut AppDriver) -> Result<()> {
    let state = app.state()?;
    let visible = state["controls"]
        .as_array()
        .context("missing controls")?
        .iter()
        .any(|control| control["id"] == "file:src/main.rs");
    if !visible {
        app.click("folder:src")?;
        // The folder is listed off the UI thread; its rows appear a frame or more after the click.
        app.wait_for("expanded src folder", |state| {
            state["controls"].as_array().is_some_and(|controls| {
                controls
                    .iter()
                    .any(|control| control["id"] == "file:src/main.rs")
            })
        })?;
    }
    app.click("file:src/main.rs")?;
    app.wait_for("source editor", |state| {
        state["editor_text"]
            .as_str()
            .is_some_and(|text| text.contains("after"))
    })?;
    Ok(())
}

fn edit_and_undo(app: &mut AppDriver) -> Result<String> {
    app.click("editor-input")?;
    app.window.type_text(" // intención Ω")?;
    let state = app.wait_for("Unicode editor input", |state| {
        state["editor_text"]
            .as_str()
            .is_some_and(|text| text.contains("intención Ω"))
    })?;
    ensure!(
        state["editor_dirty"] == true,
        "native edit did not mark document dirty"
    );
    let edited = editor_text(&state)?.to_owned();
    editor_action(app, "editor-undo")?;
    app.wait_for("editor undo", |state| state["editor_text"] != edited)?;
    editor_action(app, "editor-redo")?;
    app.wait_for("editor redo", |state| state["editor_text"] == edited)?;
    Ok(edited)
}

fn external_conflict(app: &mut AppDriver, width: u32) -> Result<()> {
    const EXTERNAL: &str = "// Changed outside Orin\nfn main() {}\n";
    fs::write(app.fixture_file("src/main.rs"), EXTERNAL)?;
    app.click("editor-input")?;
    app.window.type_text(" local")?;
    let state = app.wait_for("second local edit", |state| state["editor_dirty"] == true)?;
    let local = editor_text(&state)?.to_owned();
    editor_action(app, "editor-save")?;
    let state = app.wait_for("visible external change conflict", |state| {
        state["editor_conflict"] == true
    })?;
    ensure!(
        editor_text(&state)? == local,
        "conflict discarded unsaved edits"
    );
    ensure!(
        fs::read_to_string(app.fixture_file("src/main.rs"))? == EXTERNAL,
        "conflict overwrote external changes"
    );
    let capture = app.capture_settled()?;
    pixels::assert_real_pixels(&capture)?;
    pixels::assert_visible_controls(&capture, &state)?;
    snapshots::assert_snapshot(&format!("editor-conflict-{width}"), &capture)?;
    editor_action(app, "editor-reload")?;
    app.wait_for("explicit conflict reload", |state| {
        state["editor_text"] == EXTERNAL
            && state["editor_dirty"] == false
            && state["editor_conflict"] == false
    })?;
    Ok(())
}

fn editor_text(state: &Value) -> Result<&str> {
    state["editor_text"]
        .as_str()
        .context("state.editor_text must be a string")
}

fn editor_action(app: &mut AppDriver, action: &str) -> Result<()> {
    // An error banner moves the toolbar; wait for its painted position before clicking it.
    app.capture_settled()?;
    app.click("editor-actions")?;
    app.wait_for("editor actions menu", |state| {
        state["controls"]
            .as_array()
            .is_some_and(|controls| controls.iter().any(|control| control["id"] == action))
    })?;
    app.click(action)
}

/// Start on the fixture project with `src/main.rs` open in the editor.
fn source_open() -> Result<AppDriver> {
    let mut app = AppDriver::start()?;
    app.resize(1280, 800)?;
    open_source(&mut app)?;
    Ok(app)
}

/// The programmer's keys in a real window: typing closes pairs, Ctrl+/ comments the line, and
/// Alt+↓ moves it; the edits mark the file unsaved.
pub fn programmer_keys() -> Result<()> {
    let mut app = source_open()?;
    app.editor().go_to_start()?;
    app.editor().type_text("fn helper() {}")?;
    app.editor().press("enter")?;
    app.editor()
        .wait_for_text("typed helper with closed pairs", |text| {
            text.starts_with("fn helper() {}\nfn main() {")
        })?;
    app.editor().press("ctrl-/")?;
    app.editor()
        .wait_for_text("commented main", |text| text.contains("\n// fn main() {\n"))?;
    app.editor().press("alt-down")?;
    let state = app.editor().wait_for_text("moved line", |text| {
        text.contains("println!(\"after\");\n// fn main() {")
    })?;
    ensure!(
        state["editor_dirty"] == true,
        "the edits did not mark the file unsaved"
    );
    app.shutdown()
}

/// Ctrl+F finds "fn" twice in the edited file and Escape closes the bar, leaving the ● of the
/// unsaved tab; both as reviewed.
pub fn find_bar_counts_matches_and_closes() -> Result<()> {
    let mut app = source_open()?;
    app.editor().make_programmer_edits()?;
    app.editor().find("fn")?;
    let state = app.wait_for("two matches", |state| state["editor_find"]["count"] == 2)?;
    assert_screen(&mut app, &state, "editor-find-1280")?;
    let state = app.editor().close_find()?;
    let capture = app.capture_settled()?;
    pixels::assert_visible_controls(&capture, &state)?;
    snapshots::assert_snapshot("editor-unsaved-1280", &capture)?;
    app.shutdown()
}

/// Ctrl+S writes the edited text to the file.
pub fn ctrl_s_saves_the_edits() -> Result<()> {
    let mut app = source_open()?;
    app.editor().make_programmer_edits()?;
    app.editor().save()?;
    let saved = fs::read_to_string(app.fixture_file("src/main.rs"))?;
    ensure!(saved.starts_with(TYPED_HELPER), "Save wrote {saved:?}");
    app.shutdown()
}
