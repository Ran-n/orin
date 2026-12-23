/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 04:27:14.033526
+ Revised: 	2026/12/23 19:16:35.841784
*/

//! Accept and Reject on one change in the conversation: the agent makes two changes to
//! src/main.rs; the second is accepted, the first rejected, and only the first leaves the file.

use super::{both_in_diff, capture, has};
use crate::rendered::driver::AppDriver;
use anyhow::{Result, ensure};
use serde_json::Value;

/// What the fixture's `src/main.rs` says before the agent changes it, and the lines its "edit
/// twice" turn adds, one change each.
const MAIN_BEFORE: &str = "fn main() {\n    println!(\"after\");\n}\n";
const FIRST: &str = "// first change\n";
const SECOND: &str = "// second change\n";

/// The first change is undone: no question left, the draft says so, and Changes counts and shows
/// only the second.
fn first_undone(state: &Value) -> bool {
    let diff = state["changes"]["diff_text"].as_str().unwrap_or_default();
    !has(state, "change-undo-edit-1-0")
        && draft(state).starts_with("I undid your change to src/main.rs (line 4).")
        && state["changes"]["files"][0]["change"]["added"] == 4
        && diff.contains("// second change")
        && !diff.contains("// first")
}

fn draft(state: &Value) -> &str {
    state["agent_drafts"][0]["text"]
        .as_str()
        .unwrap_or_default()
}

/// The agent's two changes, each with its own buttons; Accept the second, Reject the first: the
/// file keeps the second, the first block reads Rejected, and the draft says what was undone. In
/// the dark and the light theme.
pub fn reject_one_change_keeps_the_others() -> Result<()> {
    for theme in ["dark", "light"] {
        reject_one_change_in(theme)?;
    }
    Ok(())
}

/// The app in `theme`, with the agent's two changes made and their buttons drawn.
fn two_changes_in(theme: &str) -> Result<AppDriver> {
    let mut app = AppDriver::start_with_agent()?;
    app.resize(1280, 800)?;
    if theme == "light" {
        app.title_bar().open_settings()?;
        app.settings().choose_theme("light")?;
        app.settings().close()?;
    }
    app.agents().make_two_changes()?;
    let state = app.wait_for("each change has its buttons", |state| {
        has(state, "change-reject-edit-1-0")
            && has(state, "change-reject-edit-2-0")
            && both_in_diff(state)
    })?;
    capture(&mut app, &state, &format!("change-decision-{theme}-1280"))?;
    Ok(app)
}

fn reject_one_change_in(theme: &str) -> Result<()> {
    let mut app = two_changes_in(theme)?;
    let main = app.fixture_file("src/main.rs");
    app.click("change-accept-edit-2-0")?;
    app.wait_for("Accept marks the second change", |state| {
        !has(state, "change-accept-edit-2-0") && has(state, "change-accept-edit-1-0")
    })?;
    app.click("change-reject-edit-1-0")?;
    let state = app.wait_for("Reject asks first", |state| {
        has(state, "change-undo-edit-1-0") && both_in_diff(state)
    })?;
    capture(
        &mut app,
        &state,
        &format!("change-reject-asking-{theme}-1280"),
    )?;
    let text = std::fs::read_to_string(&main)?;
    ensure!(
        text == format!("{MAIN_BEFORE}{FIRST}{SECOND}"),
        "asking wrote: {text:?}"
    );
    app.click("change-undo-edit-1-0")?;
    let state = app.wait_for(
        "the first change is undone, noted and counted",
        first_undone,
    )?;
    let text = std::fs::read_to_string(&main)?;
    ensure!(
        text == format!("{MAIN_BEFORE}{SECOND}"),
        "Reject left: {text:?}"
    );
    ensure!(
        !has(&state, "change-reject-edit-1-0"),
        "a rejected change offers Reject"
    );
    capture(&mut app, &state, &format!("change-decided-{theme}-1280"))?;
    reject_what_is_left(&mut app)?;
    app.shutdown()
}

/// Changes' Reject after one change was undone on its own: it undoes only the change left.
fn reject_what_is_left(app: &mut AppDriver) -> Result<()> {
    let main = app.fixture_file("src/main.rs");
    app.click("changes-reject")?;
    app.wait_for("Reject asks first", |state| has(state, "changes-undo"))?;
    app.click("changes-undo")?;
    app.wait_for("the file is as before the agent", |_| {
        std::fs::read_to_string(&main).is_ok_and(|text| text == MAIN_BEFORE)
    })?;
    Ok(())
}

/// A tab holding unsaved edits to the file stands in the way: Reject says so under the change and
/// writes nothing. The agent reports the file by its full path, as real agents do.
pub fn an_unsaved_tab_holds_off_rejecting_one_change() -> Result<()> {
    let mut app = AppDriver::start_with_agent()?;
    app.resize(1280, 800)?;
    app.agents().make_two_changes()?;
    let main = app.fixture_file("src/main.rs");
    app.wait_for("each change has its buttons", |state| {
        has(state, "change-reject-edit-1-0")
    })?;
    app.click("diff-open-edit-1-0")?;
    app.wait_for("Changes shows the file", |state| {
        state["changes"]["files"][0]["path"] == "src/main.rs"
    })?;
    app.click("changes-open")?;
    app.wait_for("the file is open", |state| {
        state["editor_text"]
            .as_str()
            .is_some_and(|text| text.contains("// second change"))
    })?;
    app.click("editor-input")?;
    app.window.type_text(" mine")?;
    app.wait_for("the tab has unsaved edits", |state| {
        state["editor_dirty"] == true
    })?;
    app.click("change-reject-edit-1-0")?;
    app.wait_for("Reject asks first", |state| {
        has(state, "change-undo-edit-1-0")
    })?;
    app.click("change-undo-edit-1-0")?;
    app.wait_for("Reject says why it can't", |state| {
        state["agent_change_notes"][0][0] == "Save or reload src/main.rs first"
    })?;
    let text = std::fs::read_to_string(&main)?;
    ensure!(
        text == format!("{MAIN_BEFORE}{FIRST}{SECOND}"),
        "the refusal wrote: {text:?}"
    );
    app.shutdown()
}
