/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:19.861842
+ Revised: 	2026/12/02 20:55:00.962102
*/

//! Go to the last message: with a key given to it in Settings › Keyboard (it has none by
//! default), it rings the conversation's last reply; Escape gives the keyboard back to the box; in
//! the dark and the light theme.

use super::{approve, capture, diff_shown, has, prompt, session, start_the_agent, wait_permission};
use crate::rendered::{driver::AppDriver, fixture::LaunchOptions, privacy};
use anyhow::Result;
use serde_json::json;
use std::{fs, path::PathBuf};

const RING: &str = "conversation-row-ring";
/// The key the test gives Go to the last message.
const KEY: &str = "ctrl-alt-l";

/// The app with the fixture agent, Go to the last message on `KEY`, in `theme`.
fn started(theme: &str) -> Result<AppDriver> {
    let scratch = privacy::scratch()?;
    let settings = json!({
        "schema_version": 3,
        "appearance": {"theme": theme},
        "keymap": {"overrides": {"focus_last_message": [KEY]}},
    });
    fs::write(scratch.path().join("settings.json"), settings.to_string())?;
    let options = LaunchOptions {
        open_project: true,
        agent_program: Some(PathBuf::from(env!("CARGO_BIN_EXE_orin-test-agent"))),
        ..LaunchOptions::default()
    };
    AppDriver::start_in(scratch, options)
}

pub fn the_last_message_takes_the_keyboard() -> Result<()> {
    for theme in ["dark", "light"] {
        let mut app = started(theme)?;
        app.resize(1280, 800)?;
        start_the_agent(&mut app)?;
        prompt(&mut app, "Say hello")?;
        wait_permission(&mut app)?;
        approve(&mut app)?;
        app.wait_for("the reply", |state| {
            session(state).is_some_and(|agent| agent["status"] == "Ready")
        })?;
        app.press(KEY)?;
        let state = app.wait_for("the last reply ringed", |state| {
            has(state, RING) && diff_shown(state)
        })?;
        capture(
            &mut app,
            &state,
            &format!("agent-last-message-{theme}-1280"),
        )?;
        app.press("escape")?;
        app.wait_for("the ring gone", |state| !has(state, RING))?;
        app.shutdown()?;
    }
    Ok(())
}
