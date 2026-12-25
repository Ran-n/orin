/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:51.020734
+ Revised: 	2026/12/02 16:35:23.188806
*/

//! An open project: every region on screen, the project menu, and the account menu.

use super::{
    assertions::*, driver::AppDriver, layout_flow::assert_regions_side_by_side, pixels, state::*,
};
use anyhow::{Result, ensure};

/// Start on the fixture project at `viewport` and wait for its shell and Git status.
fn loaded_workspace((width, height): Viewport) -> Result<(AppDriver, serde_json::Value)> {
    let mut app = AppDriver::start()?;
    app.resize(width, height)?;
    let state = app.workspace().wait_loaded()?;
    Ok((app, state))
}

/// Every region side by side, every control whole, the unavailable agents dimmed, as reviewed.
pub fn workspace_is_drawn_at(viewport: Viewport) -> Result<()> {
    let (mut app, state) = loaded_workspace(viewport)?;
    assert_regions_side_by_side(&state, viewport.0 as f64)?;
    pixels::assert_disabled_agents(&app.capture_settled()?, &state)?;
    assert_screen(&mut app, &state, &format!("workspace-{}", viewport.0))?;
    app.shutdown()
}

/// The shell starts with the project but waits in the closed drawer until asked for.
pub fn the_shell_waits_in_the_closed_drawer() -> Result<()> {
    let (mut app, state) = loaded_workspace(WIDE)?;
    ensure!(
        state["layout"]["terminal_open"] == false,
        "the automatic shell opened the drawer: {}",
        state["layout"]
    );
    app.shutdown()
}

/// Like VS Code: the branch in the status bar, Git decorations in Files, ignored output greyed.
pub fn git_status_marks_the_branch_and_the_files() -> Result<()> {
    let (mut app, state) = loaded_workspace(WIDE)?;
    let git = &state["git"];
    ensure!(git["branch"] == "main", "branch is shown: {git}");
    ensure!(
        git["files"]["README.md"] == "A" && git["files"]["src/main.rs"] == "A",
        "staged new files are marked A: {git}"
    );
    ensure!(
        git["ignored"]
            .as_array()
            .is_some_and(|ignored| ignored.contains(&"target".into())),
        "ignored build output is reported: {git}"
    );
    assert_control_absent(&state, "git-target")?;
    app.shutdown()
}

/// The title bar, status bar, Files and the review offer their VS Code-style controls.
pub fn the_workspace_offers_its_controls() -> Result<()> {
    let (mut app, state) = loaded_workspace(WIDE)?;
    assert_controls_drawn(
        &state,
        &[
            "git-README.md",
            "git-src",
            "status-branch",
            "status-terminal",
            "project-menu-button",
            "toggle-agents",
            "toggle-review",
            "open-accounts",
            "open-settings",
            "new-agent",
            "review-tab-files",
            "refresh-project",
            "review-wide",
        ],
    )?;
    app.shutdown()
}

/// The empty conversation's Orin button is disabled while no agent can run it, and it offers
/// the way to set one up.
pub fn unavailable_agents_are_disabled_and_set_up_is_offered() -> Result<()> {
    let (mut app, state) = loaded_workspace(WIDE)?;
    assert_disabled(&state, "start-orin")?;
    assert_enabled(&state, "setup-agents")?;
    app.shutdown()
}

/// File-type and folder-role icons in the default GRUVBOX_DARK palette, and the ignored
/// `target/` with a grey name.
pub fn file_icons_are_coloured_by_kind_at(viewport: Viewport) -> Result<()> {
    let (mut app, state) = loaded_workspace(viewport)?;
    let capture = app.capture_settled()?;
    pixels::assert_icon_color(&capture, &state, "file:README.md", [0x83, 0xa5, 0x98])?; // Readme: syntax.link
    pixels::assert_icon_color(&capture, &state, "file:Cargo.toml", [0xfa, 0xbd, 0x2f])?; // Config: syntax.type_name
    pixels::assert_icon_color(&capture, &state, "file:.gitignore", [0xb8, 0xbb, 0x26])?; // Git: syntax.string
    pixels::assert_icon_color(&capture, &state, "folder:src", [0x83, 0xa5, 0x98])?; // Source: accent
    pixels::assert_icon_color(&capture, &state, "folder:tests", [0xfa, 0xbd, 0x2f])?; // Tests: syntax.type_name
    pixels::assert_label_color(&capture, &state, "folder:target", [0xa8, 0x99, 0x84])?; // git.ignored
    app.shutdown()
}

/// An opened well-known folder keeps its glyph and colour, and its files get theirs.
pub fn an_opened_well_known_folder_keeps_its_colour() -> Result<()> {
    let (mut app, _) = loaded_workspace(WIDE)?;
    let state = app.explorer().reveal("src/main.rs")?;
    let capture = app.capture_settled()?;
    pixels::assert_icon_color(&capture, &state, "folder:src", [0x83, 0xa5, 0x98])?;
    pixels::assert_icon_color(&capture, &state, "file:src/main.rs", [0xfb, 0x49, 0x34])?; // Code: syntax.keyword
    app.explorer().toggle_folder("src")?;
    app.explorer().wait_without_file("src/main.rs")?;
    app.shutdown()
}

/// The title bar's toggle hides the review and shows it again.
pub fn the_title_bar_toggle_hides_and_shows_the_review() -> Result<()> {
    let (mut app, _) = loaded_workspace(WIDE)?;
    app.title_bar().toggle_review()?;
    app.wait_for("review hidden from the title bar", |state| {
        state["layout"]["regions"]["review"]["visible"] == false
    })?;
    app.title_bar().toggle_review()?;
    app.wait_for("review shown again", |state| {
        state["layout"]["regions"]["review"]["visible"] == true
    })?;
    app.shutdown()
}

/// Settings is a page; a region toggle returns to the regions.
pub fn a_region_toggle_leaves_the_settings_page() -> Result<()> {
    let (mut app, _) = loaded_workspace(WIDE)?;
    app.title_bar().open_settings()?;
    app.title_bar().toggle_agents()?;
    app.wait_for("back to the regions with the agents shown", |state| {
        state["page"].is_null() && state["layout"]["regions"]["agents"]["visible"] == true
    })?;
    app.shutdown()
}

pub fn account_menu_lists_agent_sign_ins_and_opens_accounts() -> Result<()> {
    let mut app = AppDriver::start()?;
    app.resize(WIDE.0, WIDE.1)?;
    app.title_bar().open_account_menu()?;
    // The menu says "Checking…" until every agent's program has answered.
    let state = app.wait_for("the sign-ins and the Git branch", |state| {
        let checked = state["accounts"].as_array();
        checked.is_some_and(|accounts| !accounts.is_empty()) && state["git"]["branch"].is_string()
    })?;
    assert_controls_drawn(
        &state,
        &[
            "account-menu-agent-claude",
            "account-menu-agent-codex",
            "account-menu-agent-gemini",
        ],
    )?;
    // Signed out, the Orin account offers its sign-in, which opens Settings › Accounts.
    assert_enabled(&state, "account-menu-sign-in")?;
    assert_control_absent(&state, "account-menu-sign-out")?;
    assert_screen(&mut app, &state, "account-menu-1280")?;
    app.click("account-menu-manage")?;
    let state = app.wait_for("accounts settings", |state| {
        state["settings_page"] == "accounts" && !has_control(state, "account-menu-manage")
    })?;
    ensure!(state["page"] == "settings", "the Settings page is open");
    app.shutdown()
}
