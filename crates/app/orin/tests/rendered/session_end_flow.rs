// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:44.435279
//+ Revised: 	2026/11/24 11:25:44.435279
// -----------------------------------------------------------------------------

//! The end of the Windows session, asked of the real window with the messages Windows itself sends:
//! unsaved edits hold it back, and otherwise the settings are saved before Orin answers and it
//! exits.

use super::{driver::AppDriver, state::has_control};
use anyhow::{Result, ensure};
use std::time::Duration;
use windows::Win32::UI::WindowsAndMessaging::{WM_ENDSESSION, WM_QUERYENDSESSION};

/// Windows gives a program five seconds to answer; a test on a loaded machine gives it longer.
const ANSWER: Duration = Duration::from_secs(15);
const EXIT: Duration = Duration::from_secs(15);
const ENDING: usize = 1;

/// With nothing to lose the session may end; the settings are on disk once the window has answered.
pub fn the_session_end_saves_and_exits() -> Result<()> {
    let mut app = AppDriver::start()?;
    app.press("ctrl-b")?;
    app.wait_for("agents hidden", |state| {
        !has_control(state, "region-agents")
    })?;
    let may_end = app.window.ask(WM_QUERYENDSESSION, 0, ANSWER)?;
    ensure!(may_end == 1, "nothing holds the session back");
    app.window.ask(WM_ENDSESSION, ENDING, ANSWER)?;
    let saved = app.saved_settings()?;
    ensure!(
        saved["layout"]["supervisor"]["agents"]["visible"] == false,
        "saved before it answered: {saved}"
    );
    let status = app.wait_exit(EXIT)?;
    ensure!(status.success(), "exited with {status}: {}", app.logs());
    let logs = app.logs();
    ensure!(
        logs.contains("the session ended"),
        "the way out is logged: {logs}"
    );
    Ok(())
}

/// Unsaved edits hold the session back and offer to discard them; when another program holds it
/// back too, Orin goes on as before.
pub fn unsaved_edits_hold_the_session_back() -> Result<()> {
    let mut app = AppDriver::start()?;
    app.click("file:README.md")?;
    app.wait_for("README open", |state| state["editor_text"].is_string())?;
    app.click("editor-input")?;
    app.window.type_text("unsaved")?;
    app.wait_for("dirty editor", |state| state["editor_dirty"] == true)?;
    let may_end = app.window.ask(WM_QUERYENDSESSION, 0, ANSWER)?;
    ensure!(may_end == 0, "the edits hold it back");
    app.wait_for("the edits are asked about", |state| {
        has_control(state, "discard-close")
    })?;
    app.window.ask(WM_ENDSESSION, 0, ANSWER)?;
    app.ensure_running()?;
    let state = app.state()?;
    ensure!(state["editor_dirty"] == true, "the edits are still there");
    Ok(())
}
