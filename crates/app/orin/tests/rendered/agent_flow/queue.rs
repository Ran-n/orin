// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 00:11:24.669667
//+ Revised: 	2026/11/29 03:04:28.400335
// -----------------------------------------------------------------------------

//! A message sent while the agent works waits above the message box, beside Send and Stop, and
//! goes out by itself once the turn ends; in the dark and the light theme.

use super::{approve, capture, enabled, has, prompt, session, start_the_agent, wait_permission};
use crate::rendered::driver::AppDriver;
use anyhow::{Context, Result, ensure};

/// What the fixture answers with a report and no permission, so the queued turn ends by itself.
const QUEUED: &str = "Report your progress.";

pub fn queued_message_goes_out_when_the_turn_ends() -> Result<()> {
    for theme in ["dark", "light"] {
        let mut app = AppDriver::start_with_agent()?;
        app.resize(1280, 800)?;
        if theme == "light" {
            light_theme(&mut app)?;
        }
        start_the_agent(&mut app)?;
        queue_during_a_turn(&mut app, theme)?;
        sent_after_the_turn(&mut app)?;
        app.shutdown()?;
        app.assert_log_file_keeps_private(&[QUEUED])?;
    }
    Ok(())
}

fn light_theme(app: &mut AppDriver) -> Result<()> {
    app.title_bar().open_settings()?;
    app.settings().choose_theme("light")?;
    app.settings().close()?;
    Ok(())
}

/// While the agent waits on approval, a second message is queued: the box empties, the queue
/// shows it, and Send stays beside Stop.
fn queue_during_a_turn(app: &mut AppDriver, theme: &str) -> Result<()> {
    prompt(app, "Please update the main program.")?;
    wait_permission(app)?;
    prompt(app, QUEUED)?;
    let state = app.wait_for("the message waits in the queue", |state| {
        has(state, "queued-remove-0") && enabled(state, "agent-cancel") == Some(true)
    })?;
    ensure!(
        has(&state, "agent-send") && has(&state, "queued-edit-0"),
        "Send stays beside Stop and the queued message can be edited"
    );
    let agent = session(&state).context("missing ACP session")?;
    ensure!(
        !agent["messages"].to_string().contains(QUEUED),
        "a queued message is not sent while the turn runs"
    );
    capture(app, &state, &format!("agent-queue-{theme}-1280"))
}

/// Approving ends the first turn; the queued message then goes out and gets its report.
fn sent_after_the_turn(app: &mut AppDriver) -> Result<()> {
    approve(app)?;
    let state = app.wait_for("the queued message's turn", |state| {
        session(state).is_some_and(|agent| {
            agent["status"] == "Ready" && agent["messages"].to_string().contains("## Summary")
        }) && !has(state, "queued-remove-0")
    })?;
    let agent = session(&state).context("missing ACP session")?;
    let messages = agent["messages"].as_array().context("messages")?;
    let users: Vec<&str> = messages
        .iter()
        .filter(|message| message["role"] == "User")
        .filter_map(|message| message["text"].as_str())
        .collect();
    ensure!(
        users == ["Please update the main program.", QUEUED],
        "the queued message went out once, after the first: {users:?}"
    );
    Ok(())
}
