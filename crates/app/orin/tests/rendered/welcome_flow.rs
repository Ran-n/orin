/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:50.952233
+ Revised: 	2026/12/24 17:05:06.387892
*/

//! The Welcome page and the folders agents' tools are looked for in.

use super::{assertions::*, driver::AppDriver, pages::welcome::recent_count, state::*};
use anyhow::{Result, ensure};
use serde_json::Value;

/// Orin with one folder of tools of the user's own, which holds a signed-in Claude Code.
fn start_with_agent_folder() -> Result<AppDriver> {
    let scratch = super::privacy::scratch()?;
    let tools = scratch.path().join("agent tools Ω");
    std::fs::create_dir(&tools)?;
    super::fixture::write_tool(
        &tools,
        "claude",
        "@echo off\r\necho {\"loggedIn\":true,\"authMethod\":\"fixture\"}\r\n",
        "echo '{\"loggedIn\":true,\"authMethod\":\"fixture\"}'\n",
    )?;
    super::fixture::write_tool(&tools, "npx", "@exit /b 0\r\n", "exit 0\n")?;
    std::fs::write(
        scratch.path().join("settings.json"),
        serde_json::to_vec(&serde_json::json!({"tool_directories":[tools]}))?,
    )?;
    AppDriver::start_in(
        scratch,
        super::fixture::LaunchOptions {
            open_project: true,
            ..Default::default()
        },
    )
}

pub fn custom_agent_folder_is_used_and_can_be_removed() -> Result<()> {
    let mut app = start_with_agent_folder()?;
    app.click("open-settings")?;
    app.click("settings-section-accounts")?;
    app.wait_for("configured Claude installation", |state| {
        state["accounts"].as_array().is_some_and(|accounts| {
            accounts.iter().any(|account| {
                account["id"] == "claude" && account["sign_in"]["state"] == "signed_in"
            })
        }) && has_control(state, "agent-remove-tool-folder-0")
    })?;
    app.click("agent-remove-tool-folder-0")?;
    app.wait_for("removed tool folder", |state| {
        state["accounts"].as_array().is_some_and(|accounts| {
            accounts
                .iter()
                .any(|account| account["id"] == "claude" && account["sign_in"]["state"] == "no_cli")
        })
    })?;
    app.wait_for_saved("removed tool folder", |saved| {
        saved.get("tool_directories").is_none()
    })?;
    app.shutdown()
}

/// Start without a project, with the fixture and a since-deleted folder remembered, at `viewport`.
fn welcome_with_recent_folders((width, height): Viewport) -> Result<(AppDriver, Value)> {
    let mut app = AppDriver::start_with_recent_projects()?;
    app.resize(width, height)?;
    let state = app.welcome().wait_with_recent_folders()?;
    Ok((app, state))
}

/// Open the fixture from Recent (after forgetting the deleted folder) and wait for its shell.
fn project_from_recent() -> Result<AppDriver> {
    let (mut app, _) = welcome_with_recent_folders(WIDE)?;
    app.welcome().forget(1)?;
    app.welcome().open_recent(0)?;
    app.wait_for("terminal autostart", |state| {
        state["terminal"]["running"] == true
    })?;
    Ok(app)
}

/// The first open, without a project, shows the Welcome page as reviewed at `viewport`.
pub fn the_welcome_page_is_drawn_at(viewport: Viewport) -> Result<()> {
    let (mut app, state) = welcome_with_recent_folders(viewport)?;
    ensure!(
        state["project_root"].is_null(),
        "test must not load the user's project"
    );
    assert_screen(&mut app, &state, &format!("welcome-{}", viewport.0))?;
    app.shutdown()
}

/// Welcome offers its first steps and the remembered folders.
pub fn welcome_offers_first_steps_and_recent_folders() -> Result<()> {
    let (mut app, state) = welcome_with_recent_folders(WIDE)?;
    assert_controls_drawn(
        &state,
        &[
            "welcome-page",
            "welcome-open-folder",
            "welcome-settings",
            "welcome-step-theme",
            "welcome-step-agents",
            "welcome-step-layout",
            "recent-0",
            "recent-remove-0",
            "open-welcome",
            "command-center",
            "open-accounts",
        ],
    )?;
    app.shutdown()
}

/// A Recent folder's × forgets it.
pub fn a_recent_folder_can_be_forgotten() -> Result<()> {
    let (mut app, _) = welcome_with_recent_folders(WIDE)?;
    let state = app.welcome().forget(1)?;
    ensure!(
        recent_count(&state) == 1,
        "the folder was not forgotten: {}",
        state["recent_projects"]
    );
    app.shutdown()
}

/// A folder opened from Recent moves to the top of the list, and its shell starts with it.
pub fn a_recent_folder_opens_first_in_the_list_with_its_shell() -> Result<()> {
    let (mut app, _) = welcome_with_recent_folders(WIDE)?;
    let state = app.welcome().open_recent(0)?;
    ensure!(
        state["recent_projects"][0]
            .as_str()
            .is_some_and(|path| path.ends_with("fixture")),
        "opened folder is first in Recent: {}",
        state["recent_projects"]
    );
    app.wait_for("terminal autostart", |state| {
        state["terminal"]["running"] == true
    })?;
    app.shutdown()
}

/// An automatically started shell must not prevent project navigation.
pub fn the_project_menu_stays_usable_while_the_shell_runs() -> Result<()> {
    let mut app = project_from_recent()?;
    app.click("project-menu-button")?;
    app.wait_for("open remains enabled while the terminal runs", |state| {
        control_enabled(state, "project-menu-open") == Some(true)
    })?;
    let state = app.title_bar().close_project_menu()?;
    ensure!(
        state["error"].is_null(),
        "nothing was refused: {}",
        state["error"]
    );
    app.shutdown()
}

/// Home closes the project, including its automatically started shell, and leaves Recent usable.
pub fn home_closes_the_project_and_its_shell() -> Result<()> {
    let mut app = project_from_recent()?;
    app.title_bar().go_home()?;
    let state = app.welcome().wait_after_closing()?;
    assert_enabled(&state, "welcome-open-folder")?;
    ensure!(
        state["terminal"]["running"] == false,
        "Home must stop the shell"
    );
    app.wait_for_saved("closed folder", |saved| saved["project"].is_null())?;
    app.shutdown()
}

/// A project closed with Home opens again from Recent, with a new shell.
pub fn a_project_closed_with_home_reopens_from_recent() -> Result<()> {
    let mut app = project_from_recent()?;
    app.title_bar().go_home()?;
    app.welcome().wait_after_closing()?;
    app.welcome().open_recent(0)?;
    app.wait_for("reopened shell", |state| {
        state["terminal"]["running"] == true
    })?;
    app.shutdown()
}

/// Close Folder in the title bar's project menu returns to Recent; reopening from there is
/// remembered for the next run.
pub fn close_folder_returns_to_recent_and_reopening_is_remembered() -> Result<()> {
    let mut app = project_from_recent()?;
    app.title_bar().close_folder()?;
    app.wait_for("explicit Close Folder", |state| {
        state["project_root"].is_null() && control_enabled(state, "recent-0") == Some(true)
    })?;
    app.welcome().open_recent(0)?;
    // Saves can trail the state, so wait for the file to show the remembered folder.
    app.wait_for_saved("recent folders", |saved| {
        recent_count(saved) == 1 && saved["page"].is_null()
    })?;
    app.shutdown()
}
