/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:49.490087
+ Revised: 	2026/12/02 16:35:21.901068
*/

//! Settings › Accounts: each agent's sign-in, and starting one.

use super::{
    assertions::*, driver::AppDriver, fixture::LaunchOptions, pages::accounts::sign_in_state,
    privacy, state::*,
};
use anyhow::{Result, ensure};
use serde_json::Value;
use std::fs;

/// Start on the fixture project at `viewport`, wait for its shell (quitting while the shell is
/// still starting can outlast the driver's shutdown limit), and open Accounts from the title
/// bar's menu.
fn accounts_page((width, height): Viewport) -> Result<(AppDriver, Value)> {
    let mut app = AppDriver::start()?;
    app.resize(width, height)?;
    app.workspace().wait_loaded()?;
    let state = app.accounts().open_from_menu()?;
    Ok((app, state))
}

/// Only the stand-in `codex` CLI is installed: it is signed out, the others have no CLI.
pub fn each_agent_shows_its_sign_in() -> Result<()> {
    let (mut app, state) = accounts_page(WIDE)?;
    ensure!(
        sign_in_state(&state, "claude") == Some("no_cli")
            && sign_in_state(&state, "gemini") == Some("no_cli")
            && sign_in_state(&state, "codex") == Some("signed_out"),
        "unexpected account states: {}",
        state["accounts"]
    );
    app.shutdown()
}

/// Sign in is offered for an installed CLI and withheld for a missing one.
pub fn sign_in_is_offered_only_for_an_installed_agent() -> Result<()> {
    let (mut app, state) = accounts_page(WIDE)?;
    assert_disabled(&state, "account-sign-in-claude")?;
    assert_enabled(&state, "account-sign-in-codex")?;
    app.shutdown()
}

/// A missing CLI gets its installation guide on its own card; an installed one doesn't; and a
/// folder to look for agents' tools in can be added.
pub fn a_missing_agent_offers_its_installation_guide() -> Result<()> {
    let (mut app, state) = accounts_page(WIDE)?;
    assert_enabled(&state, "agent-install-claude")?;
    assert_enabled(&state, "agent-install-gemini")?;
    assert_control_absent(&state, "agent-install-codex")?;
    assert_enabled(&state, "agent-add-tool-folder")?;
    app.shutdown()
}

/// The account cards hold two lines each, and the page is drawn as reviewed at `viewport`.
pub fn the_accounts_page_is_drawn_at(viewport: Viewport) -> Result<()> {
    let (mut app, state) = accounts_page(viewport)?;
    assert_shorter_than(&state, "account-card-claude", 90.0)?;
    assert_shorter_than(&state, "account-card-codex", 90.0)?;
    assert_shorter_than(&state, "account-card-gemini", 90.0)?;
    assert_screen(
        &mut app,
        &state,
        &format!("settings-accounts-{}", viewport.0),
    )?;
    app.shutdown()
}

/// Sign in runs the agent's own login in the terminal, which opens to show it.
pub fn signing_in_runs_the_login_in_the_terminal() -> Result<()> {
    let (mut app, _) = accounts_page(WIDE)?;
    app.accounts().sign_in("codex")?;
    let state = app.wait_for("codex login in the terminal", |state| {
        state["settings_page"].is_null()
            && state["terminal"]["output"]
                .as_str()
                .is_some_and(|output| output.contains("FAKE CODEX LOGIN"))
    })?;
    ensure!(
        state["layout"]["terminal_open"] == true,
        "the terminal is hidden while the sign-in runs"
    );
    ensure!(
        !state["terminal"]["output"]
            .as_str()
            .unwrap_or_default()
            .contains("oauth"),
        "a real agent login started instead of the checked stand-in"
    );
    app.shutdown()
}

/// Orin on the fixture project in `theme`, with the stand-in Codex signed in.
fn with_codex_signed_in(theme: &str) -> Result<AppDriver> {
    let scratch = privacy::scratch()?;
    let agents = scratch.path().join("agent-bin");
    fs::create_dir_all(&agents)?;
    fs::write(agents.join("codex-signed-in"), "")?;
    let settings = serde_json::json!({"schema_version": 3, "appearance": {"theme": theme}});
    fs::write(scratch.path().join("settings.json"), settings.to_string())?;
    let options = LaunchOptions {
        open_project: true,
        ..LaunchOptions::default()
    };
    let mut app = AppDriver::start_in(scratch, options)?;
    app.resize(WIDE.0, WIDE.1)?;
    app.workspace().wait_loaded()?;
    Ok(app)
}

/// A signed-in Codex offers Sign out, asks in place, then runs its own logout in the terminal;
/// in the dark and the light theme.
pub fn signing_out_asks_then_runs_the_logout() -> Result<()> {
    for theme in ["dark", "light"] {
        let mut app = with_codex_signed_in(theme)?;
        let state = app.accounts().open_from_menu()?;
        ensure!(
            sign_in_state(&state, "codex") == Some("signed_in"),
            "the stand-in isn't signed in: {}",
            state["accounts"]
        );
        assert_enabled(&state, "account-sign-out-codex")?;
        assert_control_absent(&state, "account-sign-out-claude")?;
        app.click("account-sign-out-codex")?;
        let state = app.wait_for("the question", |state| {
            control_enabled(state, "account-sign-out-confirm-codex") == Some(true)
        })?;
        assert_screen(
            &mut app,
            &state,
            &format!("settings-accounts-sign-out-{theme}"),
        )?;
        app.click("account-sign-out-confirm-codex")?;
        app.wait_for("codex logout in the terminal", |state| {
            state["settings_page"].is_null()
                && state["terminal"]["output"]
                    .as_str()
                    .is_some_and(|output| output.contains("FAKE CODEX LOGOUT"))
        })?;
        app.shutdown()?;
    }
    Ok(())
}
