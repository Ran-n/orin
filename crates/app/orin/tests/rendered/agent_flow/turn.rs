// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 17:36:23.402417
//+ Revised: 	2026/11/18 17:02:00.639112
// -----------------------------------------------------------------------------

//! One agent's turn at two window sizes: start it, ask for a change, approve the permission,
//! review the change, cancel a second turn, and read the formatted report.

use super::{approve, capture, enabled, has, prompt, session, start_the_agent, wait_permission};
use crate::rendered::driver::AppDriver;
use anyhow::{Context, Result, ensure};
use std::fs;

pub fn run() -> Result<()> {
    for (width, height) in [(1280, 800), (1000, 680)] {
        let mut app = AppDriver::start_with_agent()?;
        app.resize(width, height)?;
        start_the_agent(&mut app)?;
        let changed = approved_change(&mut app, width)?;
        open_the_folded_run(&mut app)?;
        review_changed_file(&mut app)?;
        cancel_turn(&mut app, &changed)?;
        report(&mut app, width)?;
        app.shutdown()?;
        app.assert_log_file_keeps_private(&[
            "Please update the main program.",
            "I can update src/main.rs.",
        ])?;
    }
    Ok(())
}

/// Ask for a change, check nothing is written before approval, approve it, and return the
/// changed file's text.
fn approved_change(app: &mut AppDriver, width: u32) -> Result<String> {
    let original = fs::read_to_string(app.fixture_file("src/main.rs"))?;
    prompt(app, "Please update the main program.")?;
    wait_permission(app)?;
    ensure!(
        fs::read_to_string(app.fixture_file("src/main.rs"))? == original,
        "agent wrote before explicit approval"
    );
    // While the agent waits, the one action beside the message box is Stop. Controls are
    // reported from the last painted frame, which can trail the session status.
    let state = app.wait_for("a busy agent shows Stop in place of Send", |state| {
        enabled(state, "agent-cancel") == Some(true) && !has(state, "agent-send")
    })?;
    ensure!(
        has(&state, "tool-look-1") && has(&state, "tool-out-edit-1"),
        "a run waiting on permission is drawn open, with the waiting call's output"
    );
    capture(app, &state, &format!("agent-permission-{width}"))?;
    approve(app)?;
    let state = app.wait_for("completed ACP fixture turn", |state| {
        session(state).is_some_and(|agent| {
            agent["status"] == "Ready"
                && agent["messages"]
                    .to_string()
                    .contains("Updated src/main.rs.")
        }) && state["changes"]["diff_text"]
            .as_str()
            .is_some_and(|diff| diff.contains("Created with Orin"))
    })?;
    // The review opens on Changes and reads the diff in the background; capturing before it
    // arrives would record "Loading…" one run and the diff the next.
    capture(app, &state, &format!("agent-complete-{width}"))?;
    let changed = fs::read_to_string(app.fixture_file("src/main.rs"))?;
    ensure!(
        changed.contains("Created with Orin"),
        "approved agent did not write the fixture file"
    );
    Ok(changed)
}

fn review_changed_file(app: &mut AppDriver) -> Result<()> {
    let state = app.state()?;
    let control = state["controls"]
        .as_array()
        .context("missing changed-file controls")?
        .iter()
        .filter_map(|control| control["id"].as_str())
        .find(|id| {
            id.starts_with("changed-file-") && id.replace('\\', "/").ends_with("src/main.rs")
        })
        .context("the actual changed-file review link was not rendered")?
        .to_owned();
    app.click(&control)?;
    app.wait_for("the chip shows the change's diff", |state| {
        state["open_review_tab"] == "changes"
            && state["changes"]["chosen"] == "src/main.rs"
            && state["changes"]["diff_text"]
                .as_str()
                .is_some_and(|diff| diff.contains("Created with Orin"))
    })?;
    app.click("changes-open")?;
    app.wait_for("reviewed agent change in editor", |state| {
        state["editor_text"]
            .as_str()
            .is_some_and(|text| text.contains("Created with Orin"))
    })?;
    Ok(())
}

fn cancel_turn(app: &mut AppDriver, previous: &str) -> Result<()> {
    prompt(app, "Make another change, but wait for my permission.")?;
    wait_permission(app)?;
    app.click("agent-cancel")?;
    let state = app.wait_for("cancelled ACP turn", |state| {
        session(state)
            .is_some_and(|agent| agent["status"] == "Ready" && agent["stop_reason"] == "cancelled")
    })?;
    ensure!(
        session(&state).context("missing ACP session")?["pending_permissions"]
            .as_array()
            .is_some_and(Vec::is_empty),
        "cancellation left an actionable permission"
    );
    ensure!(
        fs::read_to_string(app.fixture_file("src/main.rs"))? == previous,
        "cancelled agent turn changed a file"
    );
    Ok(())
}

/// The change turn's two calls fold into one line; one click lists them, a second shows the
/// edit's output, and a third folds the run again.
fn open_the_folded_run(app: &mut AppDriver) -> Result<()> {
    let state = app.state()?;
    let run = control_starting(&state, "tool-run-").context("the change turn's run line")?;
    ensure!(
        !has(&state, "tool-look-1") && !has(&state, "tool-out-edit-1"),
        "a finished run is folded to one line"
    );
    ensure!(has(&state, "thought-1"), "the reasoning is one line");
    app.click(&run)?;
    app.wait_for("the run lists its calls", |state| {
        has(state, "tool-look-1") && has(state, "tool-edit-1") && !has(state, "tool-out-edit-1")
    })?;
    app.click("tool-edit-1")?;
    app.wait_for("the call shows its output", |state| {
        has(state, "tool-out-edit-1")
    })?;
    app.click(&run)?;
    app.wait_for("the run folds again", |state| !has(state, "tool-edit-1"))?;
    Ok(())
}

fn control_starting(state: &serde_json::Value, prefix: &str) -> Option<String> {
    state["controls"]
        .as_array()?
        .iter()
        .filter_map(|control| control["id"].as_str())
        .find(|id| id.starts_with(prefix))
        .map(str::to_owned)
}

/// A turn with a plan, a tool call between two parts of the reply, and a Markdown reply.
fn report(app: &mut AppDriver, width: u32) -> Result<()> {
    prompt(app, "Report your progress.")?;
    let state = app.wait_for("progress report", |state| {
        session(state).is_some_and(|agent| {
            agent["status"] == "Ready"
                && agent["stop_reason"] == "end_turn"
                && agent["plan"].as_array().is_some_and(|plan| plan.len() == 3)
                && agent["messages"].to_string().contains("## Summary")
        }) && has(state, "agent-send")
    })?;
    let agent = session(&state).context("missing ACP session")?;
    ensure!(
        agent["error"].is_null(),
        "a malformed update ended the turn: {}",
        agent["error"]
    );
    ensure!(
        agent["plan"][0]["status"] == "completed" && agent["plan"][1]["status"] == "in_progress",
        "the latest plan replaces the first: {}",
        agent["plan"]
    );
    capture(app, &state, &format!("agent-report-{width}"))
}
