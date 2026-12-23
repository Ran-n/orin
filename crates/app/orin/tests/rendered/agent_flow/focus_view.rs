/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:19.829700
+ Revised: 	2026/12/23 19:16:35.729553
*/

//! The focus view: a turn of two edits reads as the message, one "2 steps" line and the reply;
//! a click on the line opens the turn's steps; in the dark and the light theme.

use super::{both_in_diff, capture, has, prompt, session, start_the_agent};
use crate::rendered::{driver::AppDriver, fixture::LaunchOptions, privacy};
use anyhow::Result;
use serde_json::{Value, json};
use std::{fs, path::PathBuf};

/// The fold line of the first message's turn.
const LINE: &str = "steps-0";

fn started(theme: &str) -> Result<AppDriver> {
    let scratch = privacy::scratch()?;
    let settings = json!({
        "schema_version": 3,
        "appearance": {"theme": theme},
        "agent_chat": {"conversation_view": "focus"},
    });
    fs::write(scratch.path().join("settings.json"), settings.to_string())?;
    let options = LaunchOptions {
        open_project: true,
        agent_program: Some(PathBuf::from(env!("CARGO_BIN_EXE_orin-test-agent"))),
        ..LaunchOptions::default()
    };
    AppDriver::start_in(scratch, options)
}

fn call_rows(state: &Value) -> usize {
    state["controls"].as_array().map_or(0, |controls| {
        controls
            .iter()
            .filter(|control| {
                control["id"]
                    .as_str()
                    .is_some_and(|id| id.starts_with("tool-"))
            })
            .count()
    })
}

pub fn the_focus_view_folds_a_turns_steps() -> Result<()> {
    for theme in ["dark", "light"] {
        let mut app = started(theme)?;
        app.resize(1280, 800)?;
        start_the_agent(&mut app)?;
        prompt(&mut app, "edit twice")?;
        let state = app.wait_for("the turn folded", |state| {
            session(state).is_some_and(|agent| agent["status"] == "Ready")
                && has(state, LINE)
                && both_in_diff(state)
        })?;
        anyhow::ensure!(call_rows(&state) == 0, "the calls are folded");
        capture(&mut app, &state, &format!("agent-focus-{theme}-1280"))?;
        app.click(LINE)?;
        let state = app.wait_for("the steps opened", |state| {
            call_rows(state) > 0 && both_in_diff(state)
        })?;
        capture(&mut app, &state, &format!("agent-focus-open-{theme}-1280"))?;
        app.shutdown()?;
    }
    Ok(())
}
