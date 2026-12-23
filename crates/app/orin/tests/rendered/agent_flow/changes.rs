/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 14:53:55.686244
+ Revised: 	2026/12/23 19:16:35.637246
*/

//! What the agent changed: once it writes src/main.rs, the review opens on Changes with the
//! file's counts and diff; Open edits it; another agent has its own list; the shortcuts switch
//! between Changes and Files; Reject undoes the agent's edit and Accept stages the file.

use super::{capture, diff_shown};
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

/// What the fixture's `src/main.rs` says before the agent rewrites it.
const MAIN_BEFORE: &str = "fn main() {\n    println!(\"after\");\n}\n";

/// The paths Git has staged in the fixture project.
fn staged(app: &AppDriver) -> Result<String> {
    let output = std::process::Command::new("git")
        .arg("-C")
        .arg(app.fixture_file(""))
        .args(["diff", "--cached", "--name-only"])
        .output()?;
    ensure!(output.status.success(), "git diff --cached failed");
    Ok(String::from_utf8(output.stdout)?)
}

/// The row reads Accepted beside the diff of the agent's new text: waiting for the row alone, the
/// picture raced the reread.
fn accepted(state: &Value) -> bool {
    changes(state)["files"][0]["accepted"] == true
        && changes(state)["diff_text"]
            .as_str()
            .is_some_and(|diff| diff.contains("Created with Orin"))
}

/// After the agent wrote the file again, Reject undoes only that new edit: the one undone before
/// is no longer counted.
fn reject_again(app: &mut AppDriver) -> Result<()> {
    let main = app.fixture_file("src/main.rs");
    app.click("changes-reject")?;
    app.wait_for("Reject asks again", |state| {
        changes(state)["decision"] == "Undo this agent's changes to src/main.rs?"
    })?;
    app.click("changes-undo")?;
    app.wait_for("the second edit is undone", |_| {
        std::fs::read_to_string(&main).is_ok_and(|text| text == MAIN_BEFORE)
    })?;
    Ok(())
}

/// Reject asks first, then puts the file back as it was; after the agent writes it again, Accept
/// stages it and the row reads Accepted. In the dark and the light theme.
pub fn accept_and_reject_a_changed_file() -> Result<()> {
    for theme in ["dark", "light"] {
        let mut app = main_changed_by_claude()?;
        if theme == "light" {
            app.title_bar().open_settings()?;
            app.settings().choose_theme("light")?;
            app.settings().close()?;
        }
        let state = app.wait_for("Changes lists the written file and its diff", |state| {
            lists_main(state) && diff_shown(state)
        })?;
        capture(&mut app, &state, &format!("changes-decision-{theme}-1280"))?;
        app.click("changes-reject")?;
        let state = app.wait_for("Reject asks first", |state| {
            changes(state)["decision"] == "Undo this agent's changes to src/main.rs?"
        })?;
        capture(
            &mut app,
            &state,
            &format!("changes-reject-asking-{theme}-1280"),
        )?;
        app.click("changes-undo")?;
        app.wait_for("the undo is noted for the agent", |state| {
            changes(state)["decision"].is_null()
        })?;
        let text = std::fs::read_to_string(app.fixture_file("src/main.rs"))?;
        ensure!(text == MAIN_BEFORE, "Reject left: {text:?}");
        let staged_before = staged(&app)?;
        app.agents().let_claude_change_main_again()?;
        app.click("changes-accept")?;
        let state = app.wait_for("Accept marks the row beside the new diff", accepted)?;
        capture(&mut app, &state, &format!("changes-accepted-{theme}-1280"))?;
        let staged_now = staged(&app)?;
        ensure!(
            staged_now.lines().any(|line| line == "src/main.rs"),
            "not staged: {staged_now:?} (before: {staged_before:?})"
        );
        reject_again(&mut app)?;
        app.shutdown()?;
    }
    Ok(())
}
