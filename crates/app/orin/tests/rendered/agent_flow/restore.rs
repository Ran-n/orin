/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 10:21:43.067498
+ Revised: 	2026/12/02 16:35:22.398012
*/

//! Sessions come back with the project: two fixture sessions, the second waiting for a permission
//! when Orin quits, are both back after a restart in their order, the second selected again and
//! asked to continue its cut-off step; in the dark and the light theme.

use super::{capture, list::start_another, prompt};
use crate::rendered::{driver::AppDriver, fixture::LaunchOptions};
use anyhow::{Result, ensure};
use serde_json::Value;
use std::path::PathBuf;

const CONTINUE: &str =
    "Continue where you left off; Orin was restarted in the middle of your last step.";

fn sessions(state: &Value) -> Vec<&Value> {
    state["agent_sessions"]
        .as_array()
        .map(|all| all.iter().collect())
        .unwrap_or_default()
}

pub fn open_sessions_come_back_after_a_restart() -> Result<()> {
    for theme in ["dark", "light"] {
        let mut app = AppDriver::start_with_agent()?;
        app.resize(1280, 800)?;
        if theme == "light" {
            app.title_bar().open_settings()?;
            app.settings().choose_theme("light")?;
            app.settings().close()?;
        }
        two_sessions_one_cut_off(&mut app)?;
        let options = LaunchOptions {
            open_project: true,
            agent_program: Some(PathBuf::from(env!("CARGO_BIN_EXE_orin-test-agent"))),
            ..LaunchOptions::default()
        };
        let mut app = app.restart_as(options)?;
        app.resize(1280, 800)?;
        both_back(&mut app, theme)?;
        app.shutdown()?;
    }
    Ok(())
}

/// The first session answered, the second waits for a permission as Orin quits.
fn two_sessions_one_cut_off(app: &mut AppDriver) -> Result<()> {
    super::start_the_agent(app)?;
    prompt(app, "Report your progress.")?;
    app.wait_for("the first report", |state| {
        sessions(state).first().is_some_and(|agent| {
            agent["status"] == "Ready" && agent["messages"].to_string().contains("## Summary")
        })
    })?;
    start_another(app)?;
    prompt(app, "Please update the main program.")?;
    wait_permission_of_second(app)
}

/// Both sessions are back in their order, the second selected and asked to continue.
fn both_back(app: &mut AppDriver, theme: &str) -> Result<()> {
    let state = app.wait_for("both sessions back, the second continuing", |state| {
        let all = sessions(state);
        all.len() == 2
            && all.iter().all(|agent| {
                agent["messages"]
                    .to_string()
                    .contains("Earlier answer two.")
            })
            && all[1]["messages"].to_string().contains(CONTINUE)
            && state["active_agent"] == 1
    })?;
    ensure!(
        !sessions(&state)[0]["messages"]
            .to_string()
            .contains(CONTINUE),
        "a session that wasn't cut off isn't asked to continue"
    );
    capture(app, &state, &format!("agent-restored-{theme}-1280"))
}

/// The second session asks for permission: its step is under way when Orin quits.
fn wait_permission_of_second(app: &mut AppDriver) -> Result<()> {
    app.wait_for("the second session waits for permission", |state| {
        sessions(state)
            .get(1)
            .is_some_and(|agent| agent["status"] == "WaitingPermission")
    })?;
    Ok(())
}
