/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 10:02:26.426276
+ Revised: 	2026/12/23 19:16:35.796412
*/

//! The history button: a session spoken to is recorded in the project's history file; after a
//! restart (with two older sessions added to the file) the menu lists all three newest first,
//! typing filters them, and a click reopens one; in the dark and the light theme.

use super::{capture, has, prompt, session, start_the_agent};
use crate::rendered::{driver::AppDriver, fixture::LaunchOptions};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

const TASK: &str = "Report your progress.";
const HOUR: u64 = 60 * 60;

pub fn past_sessions_are_listed_filtered_and_reopened() -> Result<()> {
    for theme in ["dark", "light"] {
        let mut app = AppDriver::start_with_agent()?;
        app.resize(1280, 800)?;
        if theme == "light" {
            app.title_bar().open_settings()?;
            app.settings().choose_theme("light")?;
            app.settings().close()?;
        }
        start_the_agent(&mut app)?;
        talk(&mut app)?;
        let options = LaunchOptions {
            open_project: true,
            agent_program: Some(PathBuf::from(env!("CARGO_BIN_EXE_orin-test-agent"))),
            ..LaunchOptions::default()
        };
        let mut app = app.restart_after(options, add_older_sessions)?;
        app.resize(1280, 800)?;
        menu(&mut app, theme)?;
        app.shutdown()?;
    }
    Ok(())
}

/// The fixture's session, spoken to; its turn over, it is in the history file.
fn talk(app: &mut AppDriver) -> Result<()> {
    prompt(app, TASK)?;
    app.wait_for("the report", |state| {
        session(state).is_some_and(|agent| {
            agent["status"] == "Ready" && agent["messages"].to_string().contains("## Summary")
        })
    })?;
    let folder = app.scratch().join("sessions");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while history_file(&folder).is_err() {
        ensure!(
            std::time::Instant::now() < deadline,
            "no history file was written"
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    Ok(())
}

fn history_file(folder: &Path) -> Result<PathBuf> {
    let file = fs::read_dir(folder)?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .find(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .context("no history file yet")?;
    Ok(file)
}

/// Two sessions from earlier, as an older run of Orin would have recorded them.
fn add_older_sessions(scratch: &Path) -> Result<()> {
    let file = history_file(&scratch.join("sessions"))?;
    let mut stored: Value = serde_json::from_slice(&fs::read(&file)?)?;
    let sessions = stored["sessions"].as_array_mut().context("no sessions")?;
    ensure!(
        sessions.len() == 1 && sessions[0]["title"] == TASK,
        "{sessions:?}"
    );
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    for (id, title, ago) in [
        ("earlier-a", "Fix the login page", 2 * HOUR),
        ("earlier-b", "Add a dark theme", 30 * HOUR),
    ] {
        sessions.push(json!({"provider":"claude","session_id":id,"title":title,
            "last_active":now - ago,"reopen":"Load"}));
    }
    fs::write(&file, serde_json::to_vec_pretty(&stored)?)?;
    Ok(())
}

fn rows(state: &Value) -> usize {
    (0..10)
        .filter(|index| has(state, &format!("history-session-{index}")))
        .count()
}

fn menu(app: &mut AppDriver, theme: &str) -> Result<()> {
    app.wait_for("the history button", |state| has(state, "agent-history"))?;
    app.click("agent-history")?;
    let state = app.wait_for("three past sessions", |state| {
        rows(state) == 3 && state["git"]["branch"].is_string()
    })?;
    capture(app, &state, &format!("agent-history-{theme}-1280"))?;
    // Key presses, as the menu reads them: a posted character only reaches a text field.
    for letter in ["f", "i", "x"] {
        app.press(&format!("{letter}->{letter}"))?;
    }
    let state = app.wait_for("the search keeps one", |state| rows(state) == 1)?;
    capture(app, &state, &format!("agent-history-search-{theme}-1280"))?;
    app.click("history-session-1")?;
    // The fixture knows only its own session: an earlier one fails to reopen and leaves the
    // history, as one an agent no longer has does. It is the second session, after the open one.
    let reopened = |state: &Value| state["agent_sessions"].get(1).cloned();
    let state = app.wait_for("the reopened session", |state| {
        reopened(state).is_some_and(|agent| agent["status"] == "Failed")
    })?;
    let agent = reopened(&state).context("missing session")?;
    ensure!(
        agent["error"]
            .as_str()
            .is_some_and(|error| error.starts_with("Couldn't reopen this session")),
        "{agent}"
    );
    app.click("agent-history")?;
    app.wait_for("two left", |state| rows(state) == 2)?;
    Ok(())
}
