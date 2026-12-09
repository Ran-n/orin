/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:19.916709
+ Revised: 	2026/12/02 21:57:51.724803
*/

//! Renaming a session: a right-click on its row opens Rename and Close, Rename turns the title
//! into a field holding it, Enter keeps the typed name and Escape the old one; in the dark and the
//! light theme.

use super::{approve, capture, diff_shown, has, prompt, session, start_the_agent, wait_permission};
use crate::rendered::driver::AppDriver;
use anyhow::{Result, ensure};
use std::{thread, time::Duration};

const ROW: &str = "agent-session-0";
const FIELD: &str = "agent-rename-0";
const NAME: &str = "Fix the login page";

pub fn a_session_is_renamed_from_its_row_menu() -> Result<()> {
    for theme in ["dark", "light"] {
        let mut app = AppDriver::start_with_agent()?;
        app.resize(1280, 800)?;
        if theme == "light" {
            app.title_bar().open_settings()?;
            app.settings().choose_theme("light")?;
            app.settings().close()?;
        }
        start_the_agent(&mut app)?;
        prompt(&mut app, "look at this")?;
        wait_permission(&mut app)?;
        approve(&mut app)?;
        app.wait_for("the turn's end", |state| {
            session(state).is_some_and(|agent| agent["status"] == "Ready") && diff_shown(state)
        })?;
        renamed(&mut app, theme)?;
        escape_keeps_the_name(&mut app)?;
        app.shutdown()?;
    }
    Ok(())
}

/// The row's menu, the field, then the name kept with Enter.
fn renamed(app: &mut AppDriver, theme: &str) -> Result<()> {
    app.right_click(ROW)?;
    let state = app.wait_for("the row's menu", |state| {
        has(state, "agent-row-rename") && has(state, "agent-row-close")
    })?;
    capture(app, &state, &format!("agent-row-menu-{theme}-1280"))?;
    app.click("agent-row-rename")?;
    app.wait_for("the name field", |state| has(state, FIELD))?;
    app.window.type_text(NAME)?;
    // Typed characters arrive as window messages, apart from driver requests.
    thread::sleep(Duration::from_millis(300));
    let state = app.state()?;
    capture(app, &state, &format!("agent-renaming-{theme}-1280"))?;
    app.press("enter")?;
    let state = app.wait_for("the session named", |state| {
        session(state).is_some_and(|agent| agent["title"] == NAME) && !has(state, FIELD)
    })?;
    ensure!(has(&state, ROW), "the row is back");
    Ok(())
}

/// Escape leaves the field with the name it had.
fn escape_keeps_the_name(app: &mut AppDriver) -> Result<()> {
    app.right_click(ROW)?;
    app.wait_for("the row's menu", |state| has(state, "agent-row-rename"))?;
    app.click("agent-row-rename")?;
    app.wait_for("the name field", |state| has(state, FIELD))?;
    app.window.type_text("Something else")?;
    app.press("escape")?;
    let state = app.wait_for("the field left", |state| !has(state, FIELD))?;
    ensure!(
        session(&state).is_some_and(|agent| agent["title"] == NAME),
        "Escape kept the old name"
    );
    Ok(())
}
