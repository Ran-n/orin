// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:50.382582
//+ Revised: 	2026/11/29 18:09:38.744473
// -----------------------------------------------------------------------------

//! Personalising the look from the Settings page, and resetting the layout there.

use super::{
    assertions::*, driver::AppDriver, layout_flow::assert_regions_side_by_side,
    pages::settings::font_list_open, pixels, state::*,
};
use anyhow::{Result, ensure};
use serde_json::Value;

/// Start on the fixture project at `viewport`, hide the agents (so the layout differs from the
/// default), and open Settings on its Appearance section.
fn appearance_with_agents_hidden((width, height): Viewport) -> Result<(AppDriver, Value)> {
    let mut app = AppDriver::start()?;
    app.resize(width, height)?;
    app.press("ctrl-b")?;
    app.wait_for("agents hidden", |state| {
        !has_control(state, "region-agents")
    })?;
    app.title_bar().open_settings()?;
    let state = app.wait_for("appearance section", |state| {
        state["settings_page"] == "appearance"
    })?;
    Ok((app, state))
}

/// Light theme, text two steps larger, and the first installed code font. Returns the font.
fn personalize(app: &mut AppDriver) -> Result<String> {
    app.settings().choose_theme("light")?;
    app.settings().larger_text()?;
    app.settings().larger_text()?;
    app.wait_for("larger text", |state| state["text_size"] == 15.0)?;
    let (font, _) = app.settings().choose_first_code_font()?;
    Ok(font)
}

/// Under the default theme the files listing and an open document share the window's ground,
/// Gruvbox's hard `#1d2021`, so the side panels no longer look lighter than the editor.
pub fn the_listing_and_the_editor_share_the_hard_gruvbox_ground() -> Result<()> {
    let mut app = AppDriver::start()?;
    app.wait_for("listed project", |state| {
        has_control(state, "file:Cargo.toml")
    })?;
    app.click("file:Cargo.toml")?;
    let state = app.wait_for("the document beside its listing", |state| {
        has_control(state, "region-documents") && state["editor_text"].is_string()
    })?;
    let capture = app.capture_settled()?;
    for region in ["region-review", "region-documents"] {
        pixels::assert_ground(&capture, &state, region, pixels::HARD_GROUND)?;
    }
    app.shutdown()
}

pub fn gruvbox_dark_is_the_default_theme() -> Result<()> {
    let mut app = AppDriver::start()?;
    let state = app.state()?;
    ensure!(
        state["theme"] == "gruvbox_dark",
        "Gruvbox Dark is not the default theme: {}",
        state["theme"]
    );
    app.shutdown()
}

/// The Settings page covers the regions and is drawn as reviewed at `viewport`.
pub fn the_appearance_section_is_drawn_at(viewport: Viewport) -> Result<()> {
    let (mut app, state) = appearance_with_agents_hidden(viewport)?;
    assert_control_absent(&state, "region-conversation")?;
    assert_screen(
        &mut app,
        &state,
        &format!("settings-appearance-{}", viewport.0),
    )?;
    app.shutdown()
}

/// The light theme lights the whole window, down to the status bar.
pub fn the_light_theme_lights_the_window() -> Result<()> {
    let (mut app, _) = appearance_with_agents_hidden(WIDE)?;
    let state = app.settings().choose_theme("light")?;
    let capture = app.capture_settled()?;
    let status_bar = capture.get_pixel(capture.width() / 2, capture.height() - 4);
    ensure!(
        status_bar.0.iter().all(|channel| *channel > 200),
        "light theme status bar is not light: {status_bar:?}"
    );
    assert_screen(&mut app, &state, "settings-appearance-light-1280")?;
    app.shutdown()
}

/// Choosing a code font applies it and closes the font list.
pub fn choosing_a_code_font_closes_the_list() -> Result<()> {
    let (mut app, _) = appearance_with_agents_hidden(WIDE)?;
    let (font, state) = app.settings().choose_first_code_font()?;
    ensure!(state["code_font"] == font.as_str(), "{font} is not applied");
    ensure!(
        !font_list_open(&state),
        "the font list stays open after choosing"
    );
    app.shutdown()
}

/// Reset layout is offered once a region is hidden, restores the regions, and leaves the
/// appearance as it was.
pub fn reset_layout_restores_the_regions_and_keeps_the_look() -> Result<()> {
    let (mut app, _) = appearance_with_agents_hidden(WIDE)?;
    personalize(&mut app)?;
    let state = app.settings().section("layout")?;
    assert_enabled(&state, "reset-layout")?;
    let state = app.settings().reset_layout()?;
    assert_disabled(&state, "reset-layout")?;
    ensure!(
        state["theme"] == "light" && state["text_size"] == 15.0,
        "resetting the layout changed the appearance"
    );
    app.shutdown()
}

/// Larger text grows the controls, and the regions still fit side by side.
pub fn larger_text_grows_the_controls() -> Result<()> {
    let (mut app, _) = appearance_with_agents_hidden(WIDE)?;
    let before = control_height(&app.state()?, "project-menu-button")?;
    personalize(&mut app)?;
    app.settings().section("layout")?;
    app.settings().reset_layout()?;
    let state = app.settings().close()?;
    let after = control_height(&state, "project-menu-button")?;
    ensure!(
        after > before + 2.0,
        "controls did not grow with the text: {before} -> {after}"
    );
    assert_regions_side_by_side(&state, WIDE.0 as f64)?;
    assert_screen(&mut app, &state, "text-15-light-1280")?;
    app.shutdown()
}

/// The theme, text size and code font are saved for the next run.
pub fn the_appearance_is_remembered() -> Result<()> {
    let (mut app, _) = appearance_with_agents_hidden(WIDE)?;
    let font = personalize(&mut app)?;
    app.shutdown()?;
    let saved = app.saved_settings()?;
    ensure!(
        saved["appearance"]["theme"] == "light"
            && saved["appearance"]["text_size"] == 15.0
            && saved["appearance"]["code_font"] == font.as_str(),
        "appearance was not remembered: {saved}"
    );
    Ok(())
}

/// Settings › About: name, version, author with Breren's logo, license, links and the log folder.
pub fn settings_about_shows_who_makes_orin_and_its_log() -> Result<()> {
    let mut app = AppDriver::start()?;
    app.click("open-settings")?;
    app.wait_for("settings page", |state| !state["settings_page"].is_null())?;
    let state = app.settings().section("about")?;
    assert_controls_drawn(
        &state,
        &[
            "about-open-log",
            "about-company",
            "about-license",
            "about-third-party",
            "about-source",
            "about-releases",
            "about-changelog",
            "about-issues",
        ],
    )?;
    app.shutdown()
}

/// Settings › About is drawn as reviewed at `viewport`.
pub fn settings_about_is_drawn_at((width, height): Viewport) -> Result<()> {
    let mut app = AppDriver::start()?;
    app.resize(width, height)?;
    app.title_bar().open_settings()?;
    let state = app.settings().section("about")?;
    assert_screen(&mut app, &state, &format!("settings-about-{width}"))?;
    app.shutdown()
}
