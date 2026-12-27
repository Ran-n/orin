/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:58:21.325463
+ Revised: 	2026/12/27 04:21:49.697746
*/

//! Orin in another language: the list in Settings, a choice that applies at once and is kept, and
//! every page in Galician at the narrow size, where its longer words have the least room. The pages
//! are drawn in the dark and the light theme with nothing cut; the dark ones are reviewed images,
//! since the words are the same in both.

use super::{
    assertions::{assert_control_absent, assert_screen},
    driver::AppDriver,
    fixture::LaunchOptions,
    pixels, snapshots,
    state::{NARROW, has_control},
    update_flow::{offered_update, release_server},
};
use anyhow::{Result, ensure};
use serde_json::Value;

#[cfg(feature = "agent-fixture")]
mod agents;
#[cfg(feature = "agent-fixture")]
pub use agents::{a_chat_is_in_galician, the_agents_are_in_galician, the_layouts_are_in_galician};

const THEMES: [&str; 4] = ["gruvbox_dark", "gruvbox_light", "dark", "light"];
/// The themes every page is looked at in.
const DARK_AND_LIGHT: [&str; 2] = ["dark", "light"];

/// Settings › Appearance in `theme`, at the narrow size.
fn appearance_in(app: &mut AppDriver, theme: &str) -> Result<()> {
    app.resize(NARROW.0, NARROW.1)?;
    app.title_bar().open_settings()?;
    app.settings().section("appearance")?;
    app.settings().choose_theme(theme)?;
    Ok(())
}

/// What the window shows in Galician: whole and apart, and in the dark theme as reviewed.
fn assert_fits(app: &mut AppDriver, state: &Value, name: &str, theme: &str) -> Result<()> {
    if theme == "dark" {
        return assert_screen(app, state, &format!("galician-{name}-1000"));
    }
    let capture = app.capture_settled()?;
    snapshots::keep(&format!("galician-{name}-{theme}-1000"), &capture);
    pixels::assert_real_pixels(&capture)?;
    pixels::assert_visible_controls(&capture, state)
}

/// The open list shows each language as its flag and its own name, in every theme.
pub fn the_languages_are_listed_with_their_flags() -> Result<()> {
    let mut app = AppDriver::start()?;
    for theme in THEMES {
        appearance_in(&mut app, theme)?;
        let state = app.settings().open_languages()?;
        assert_screen(&mut app, &state, &format!("settings-language-{theme}-1000"))?;
        app.press("escape")?;
        let state = app.wait_for("the list closed", |state| {
            !has_control(state, "language-gl")
        })?;
        ensure!(
            state["settings_page"] == "appearance" && state["language"] == "en",
            "Escape closes the list alone: {state}"
        );
        app.settings().close()?;
    }
    app.shutdown()
}

/// A press beside the open list closes it and changes nothing.
pub fn a_press_outside_closes_the_languages() -> Result<()> {
    let mut app = AppDriver::start()?;
    app.title_bar().open_settings()?;
    app.settings().section("appearance")?;
    app.settings().open_languages()?;
    app.click("settings-section-appearance")?;
    let state = app.wait_for("the list closed", |state| {
        !has_control(state, "language-gl")
    })?;
    ensure!(state["language"] == "en", "no language was chosen");
    app.shutdown()
}

/// A choice shows at once, is saved, and is how Orin starts again.
pub fn a_chosen_language_is_kept() -> Result<()> {
    let mut app = AppDriver::start()?;
    app.title_bar().open_settings()?;
    app.settings().section("appearance")?;
    let state = app.settings().choose_language("gl")?;
    assert_control_absent(&state, "language-gl")?;
    app.wait_for_saved("the language", |saved| saved["language"] == "gl")?;
    let options = LaunchOptions {
        open_project: true,
        ..LaunchOptions::default()
    };
    let mut app = app.restart_after(options, |_| Ok(()))?;
    app.wait_for("Galician from the start", |state| state["language"] == "gl")?;
    app.settings().choose_language("en")?;
    app.wait_for_saved("English again", |saved| saved["language"] == "en")?;
    app.shutdown()
}

/// Every page of Settings but Updates, and Welcome.
pub fn the_pages_are_in_galician() -> Result<()> {
    for theme in DARK_AND_LIGHT {
        let mut app = AppDriver::start()?;
        appearance_in(&mut app, theme)?;
        app.settings().choose_language("gl")?;
        for section in ["appearance", "agents", "layout", "keyboard", "about"] {
            let state = app.settings().section(section)?;
            assert_fits(&mut app, &state, &format!("settings-{section}"), theme)?;
        }
        app.settings().close()?;
        let state = app.accounts().open_from_menu()?;
        assert_fits(&mut app, &state, "settings-accounts", theme)?;
        app.settings().close()?;
        app.title_bar().go_home()?;
        let state = app.wait_for("Welcome", |state| state["page"] == "welcome")?;
        assert_fits(&mut app, &state, "welcome", theme)?;
        app.shutdown()?;
    }
    Ok(())
}

/// Settings › Updates with an offer made in English, under its banner: both change with the language.
pub fn an_offered_update_is_in_galician() -> Result<()> {
    for theme in DARK_AND_LIGHT {
        let server = release_server(b"not used".to_vec());
        let (mut app, _) = offered_update(&server)?;
        app.settings().section("appearance")?;
        app.settings().choose_theme(theme)?;
        app.settings().choose_language("gl")?;
        let state = app.settings().section("updates")?;
        assert_fits(&mut app, &state, "settings-updates", theme)?;
        app.shutdown()?;
    }
    Ok(())
}
