/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:19.976549
+ Revised: 	2026/12/02 16:35:19.976549
*/

//! Ctrl+Enter chosen to send: the hint under the message box says so, Enter adds a line and
//! Ctrl+Enter sends; in the dark and the light theme.

use super::{capture, has, session, start_the_agent};
use crate::rendered::{driver::AppDriver, fixture::LaunchOptions, privacy};
use anyhow::Result;
use serde_json::{Value, json};
use std::{fs, path::PathBuf};

fn draft(state: &Value) -> &str {
    state["agent_drafts"][0]["text"]
        .as_str()
        .unwrap_or_default()
}

fn started(theme: &str) -> Result<AppDriver> {
    let scratch = privacy::scratch()?;
    let settings = json!({
        "schema_version": 3,
        "appearance": {"theme": theme},
        "agent_chat": {"send_key": "ctrl_enter"},
    });
    fs::write(scratch.path().join("settings.json"), settings.to_string())?;
    let options = LaunchOptions {
        open_project: true,
        agent_program: Some(PathBuf::from(env!("CARGO_BIN_EXE_orin-test-agent"))),
        ..LaunchOptions::default()
    };
    AppDriver::start_in(scratch, options)
}

pub fn ctrl_enter_sends_when_chosen() -> Result<()> {
    for theme in ["dark", "light"] {
        let mut app = started(theme)?;
        app.resize(1280, 800)?;
        start_the_agent(&mut app)?;
        let state = app.wait_for("the hint", |state| has(state, "agent-send"))?;
        capture(&mut app, &state, &format!("agent-send-key-{theme}-1280"))?;
        app.click("agent-prompt")?;
        app.window.type_text("two")?;
        // Typed characters arrive as window messages, apart from driver requests.
        app.wait_for("the typed word", |state| draft(state) == "two")?;
        app.press("enter")?;
        app.window.type_text("lines")?;
        app.wait_for("Enter added a line", |state| draft(state) == "two\nlines")?;
        app.press("ctrl-enter")?;
        app.wait_for("Ctrl+Enter sent it", |state| {
            draft(state).is_empty()
                && session(state)
                    .is_some_and(|agent| agent["messages"].to_string().contains("two\\nlines"))
        })?;
        app.shutdown()?;
    }
    Ok(())
}
