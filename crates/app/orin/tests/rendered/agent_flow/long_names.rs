/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 04:32:17.036414
+ Revised: 	2026/12/02 16:35:22.168853
*/

//! A session row too narrow for its task and model, in a 1000 px window: the model gives way
//! first, to a few letters, then the task; each ends with "…", and nothing runs into anything else.
//! The row shows only the model beside the task, never "Orin ·". The model's chip in the message box
//! ends its long name with "…" and keeps its arrow, inside the box, with nothing scrolled away. In
//! the dark and the light theme.

use super::{capture, has, prompt, session};
use crate::rendered::{driver::AppDriver, fixture::LaunchOptions};
use anyhow::{Result, ensure};
use std::path::PathBuf;

const LONG_TASK: &str =
    "Make the welcome screen greet returning users by name and remember their last project";

/// The fixture names its models at length.
fn long_names() -> LaunchOptions {
    LaunchOptions {
        open_project: true,
        agent_program: Some(PathBuf::from(env!("CARGO_BIN_EXE_orin-test-agent"))),
        env: vec![("ORIN_ACP_FIXTURE_MODE".to_owned(), "long-names".to_owned())],
        ..LaunchOptions::default()
    }
}

pub fn a_long_task_and_model_end_with_an_ellipsis() -> Result<()> {
    for theme in ["dark", "light"] {
        let mut app = AppDriver::start_with(long_names())?;
        if theme == "light" {
            app.title_bar().open_settings()?;
            app.settings().choose_theme("light")?;
            app.settings().close()?;
        }
        app.resize(1000, 800)?;
        app.click("start-orin")?;
        app.wait_for("the session", |state| {
            session(state).is_some_and(|agent| agent["status"] == "Ready")
        })?;
        prompt(&mut app, LONG_TASK)?;
        let state = app.wait_for("the task in its row", |state| {
            session(state).is_some_and(|agent| agent["status"] == "WaitingPermission")
                && has(state, "agent-session-0")
        })?;
        let model = session(&state).and_then(|agent| super::picker::current(agent, "model"));
        ensure!(model.is_some(), "the session runs a model");
        chips_end_inside(&state)?;
        capture(
            &mut app,
            &state,
            &format!("agent-row-long-names-{theme}-1000"),
        )?;
        app.shutdown()?;
    }
    Ok(())
}

/// Every option chip lies whole inside the window: a long model's name shrinks to "…" rather
/// than running out of the box, where it would be cut mid-letter and lose its arrow.
fn chips_end_inside(state: &serde_json::Value) -> Result<()> {
    let width = state["window_width"].as_f64().unwrap_or_default();
    let controls = state["controls"].as_array().map_or(&[][..], Vec::as_slice);
    let chips = controls.iter().filter(|control| {
        control["id"]
            .as_str()
            .is_some_and(|id| id.starts_with("agent-option-chip-"))
    });
    let mut seen = 0;
    for chip in chips {
        seen += 1;
        let right =
            chip["x"].as_f64().unwrap_or_default() + chip["width"].as_f64().unwrap_or_default();
        ensure!(
            chip["clipped_x"] != true && right <= width,
            "an option chip is cut: {chip}"
        );
    }
    ensure!(seen > 0, "the message box shows its option chips");
    Ok(())
}
