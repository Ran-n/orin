/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 09:05:49.827620
+ Revised: 	2026/12/02 16:35:22.366239
*/

//! Ctrl+Shift+T reopens the session closed last: its row comes back with the title it had, and
//! the conversation the agent replays (the fixture's two earlier exchanges) is shown; in the dark
//! and the light theme.

use super::{capture, has, prompt, session, start_the_agent};
use crate::rendered::driver::AppDriver;
use anyhow::{Context, Result, ensure};
use serde_json::Value;

const TASK: &str = "Report your progress.";

fn sessions(state: &Value) -> usize {
    state["agent_sessions"].as_array().map_or(0, Vec::len)
}

pub fn a_closed_session_reopens_with_its_conversation() -> Result<()> {
    for theme in ["dark", "light"] {
        let mut app = AppDriver::start_with_agent()?;
        app.resize(1280, 800)?;
        if theme == "light" {
            app.title_bar().open_settings()?;
            app.settings().choose_theme("light")?;
            app.settings().close()?;
        }
        start_the_agent(&mut app)?;
        talk_then_close(&mut app)?;
        reopen(&mut app, theme)?;
        app.shutdown()?;
    }
    Ok(())
}

fn talk_then_close(app: &mut AppDriver) -> Result<()> {
    prompt(app, TASK)?;
    app.wait_for("the report", |state| {
        session(state).is_some_and(|agent| {
            agent["status"] == "Ready" && agent["messages"].to_string().contains("## Summary")
        })
    })?;
    app.click("close-agent-0")?;
    app.wait_for("no session left", |state| sessions(state) == 0)?;
    Ok(())
}

fn reopen(app: &mut AppDriver, theme: &str) -> Result<()> {
    app.press("ctrl-shift-t")?;
    let state = app.wait_for("the session reopened with its conversation", |state| {
        session(state).is_some_and(|agent| {
            agent["status"] == "Ready"
                && agent["messages"]
                    .to_string()
                    .contains("Earlier answer two.")
        }) && has(state, "agent-session-0")
    })?;
    let agent = session(&state).context("missing ACP session")?;
    ensure!(
        agent["title"] == TASK,
        "the row keeps its title: {}",
        agent["title"]
    );
    ensure!(sessions(&state) == 1, "one row, the reopened one");
    capture(app, &state, &format!("agent-reopened-{theme}-1280"))?;
    app.press("ctrl-shift-t")?;
    let state = app.state()?;
    ensure!(
        sessions(&state) == 1,
        "none left to reopen: nothing happens"
    );
    Ok(())
}
