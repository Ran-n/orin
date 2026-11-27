// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 14:53:55.686244
//+ Revised: 	2026/11/23 16:00:45.954288
// -----------------------------------------------------------------------------

//! What the agent changed: once it writes src/main.rs, the review opens on Changes with the
//! file's counts and diff; Open edits it; another agent has its own list; the shortcuts switch
//! between Changes and Files.

use super::capture;
use crate::rendered::driver::AppDriver;
use anyhow::{Result, ensure};
use serde_json::Value;

fn changes(state: &Value) -> &Value {
    &state["changes"]
}

fn lists_main(state: &Value) -> bool {
    let file = &changes(state)["files"][0];
    file["path"] == "src/main.rs"
        && file["change"]["added"]
            .as_u64()
            .is_some_and(|added| added > 0)
}

/// Start the agent fixture's project with Claude having written `src/main.rs`.
fn main_changed_by_claude() -> Result<AppDriver> {
    let mut app = AppDriver::start_with_agent()?;
    app.resize(1280, 800)?;
    app.agents().let_claude_change_main()?;
    Ok(app)
}

/// Nobody picked a tab yet: the review opens on Changes by itself, with the file's counts and
/// diff, as reviewed.
pub fn review_changes() -> Result<()> {
    let mut app = main_changed_by_claude()?;
    let state = app.wait_for("Changes lists the written file", |state| {
        state["open_review_tab"] == "changes"
            && lists_main(state)
            && changes(state)["chosen"] == "src/main.rs"
            && changes(state)["diff_text"]
                .as_str()
                .is_some_and(|diff| diff.contains("+    println!(\"Created with Orin\");"))
    })?;
    ensure!(
        changes(&state)["error"].is_null(),
        "a reason beside the diff: {}",
        changes(&state)["error"]
    );
    capture(&mut app, &state, "review-changes-1280")?;
    app.shutdown()
}

/// Open beside a changed file edits it in the documents, with Changes still listed.
pub fn open_edits_a_changed_file() -> Result<()> {
    let mut app = main_changed_by_claude()?;
    app.wait_for("Changes lists the written file", lists_main)?;
    app.click("changes-open")?;
    app.wait_for("Open edits the file", |state| {
        state["open_review_tab"] == "changes"
            && state["editor_text"]
                .as_str()
                .is_some_and(|text| text.contains("Created with Orin"))
    })?;
    app.shutdown()
}

/// Another agent changed nothing; selecting the first again brings its files back.
pub fn each_agent_has_its_own_changes() -> Result<()> {
    let mut app = main_changed_by_claude()?;
    app.wait_for("Changes lists the written file", lists_main)?;
    app.agents().start_another()?;
    app.wait_for("the new agent's list is empty", |state| {
        changes(state)["count"] == 0
    })?;
    app.click("agent-session-0")?;
    app.wait_for("the first agent's files again", |state| {
        changes(state)["count"] == 1 && lists_main(state)
    })?;
    app.shutdown()
}

/// Ctrl+Shift+G shows Changes and Ctrl+Shift+E shows Files.
pub fn shortcuts_switch_between_changes_and_files() -> Result<()> {
    let mut app = main_changed_by_claude()?;
    app.wait_for("Changes lists the written file", lists_main)?;
    app.press("ctrl-shift-e")?;
    app.wait_for("Ctrl+Shift+E shows Files", |state| {
        state["open_review_tab"] == "files"
    })?;
    app.press("ctrl-shift-g")?;
    app.wait_for("Ctrl+Shift+G shows Changes", |state| {
        state["open_review_tab"] == "changes"
    })?;
    app.shutdown()
}
