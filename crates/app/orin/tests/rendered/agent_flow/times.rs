/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.008111
+ Revised: 	2026/12/02 16:35:20.008111
*/

//! Message times hidden: with Settings › Agents › Show message times off, a message shows no
//! time above it; in the dark and the light theme. (The day lines need messages from two days;
//! the rows' tests cover them with a fixed clock.)

use super::{capture, prompt, session, start_the_agent};
use crate::rendered::{driver::AppDriver, fixture::LaunchOptions, privacy};
use anyhow::Result;
use serde_json::json;
use std::{fs, path::PathBuf};

fn started(theme: &str) -> Result<AppDriver> {
    let scratch = privacy::scratch()?;
    let settings = json!({
        "schema_version": 3,
        "appearance": {"theme": theme},
        "agent_chat": {"message_times": "hidden"},
    });
    fs::write(scratch.path().join("settings.json"), settings.to_string())?;
    let options = LaunchOptions {
        open_project: true,
        agent_program: Some(PathBuf::from(env!("CARGO_BIN_EXE_orin-test-agent"))),
        ..LaunchOptions::default()
    };
    AppDriver::start_in(scratch, options)
}

pub fn message_times_can_be_hidden() -> Result<()> {
    for theme in ["dark", "light"] {
        let mut app = started(theme)?;
        app.resize(1280, 800)?;
        start_the_agent(&mut app)?;
        prompt(&mut app, "Report your progress.")?;
        let state = app.wait_for("the report", |state| {
            session(state).is_some_and(|agent| {
                agent["status"] == "Ready" && agent["messages"].to_string().contains("## Summary")
            })
        })?;
        capture(
            &mut app,
            &state,
            &format!("agent-times-hidden-{theme}-1280"),
        )?;
        app.shutdown()?;
    }
    Ok(())
}
