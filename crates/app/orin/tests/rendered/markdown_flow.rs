// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:49.997945
//+ Revised: 	2026/11/18 20:07:45.136198
// -----------------------------------------------------------------------------

//! The Markdown preview: toggling it, what it draws, and remembering it.

use super::{assertions::*, driver::AppDriver, state::*};
use anyhow::{Context, Result, ensure};
use serde_json::Value;

/// Start on the fixture project at `viewport`, open `src/main.rs`, then the README from Files.
fn readme_after_source((width, height): Viewport) -> Result<(AppDriver, Value)> {
    let mut app = AppDriver::start()?;
    app.resize(width, height)?;
    app.explorer().open("src/main.rs")?;
    app.explorer().show_files()?;
    let state = app.explorer().open("README.md")?;
    Ok((app, state))
}

/// A Rust file has no preview button.
pub fn a_source_file_has_no_preview_button() -> Result<()> {
    let mut app = AppDriver::start()?;
    app.resize(WIDE.0, WIDE.1)?;
    let state = app.explorer().open("src/main.rs")?;
    assert_control_absent(&state, "markdown-preview-toggle")?;
    app.shutdown()
}

/// A Markdown file opens as its source, with a preview button.
pub fn a_markdown_file_opens_as_source_with_a_preview_button() -> Result<()> {
    let (mut app, state) = readme_after_source(WIDE)?;
    ensure!(
        state["previewing"] == false,
        "a Markdown file opens previewed"
    );
    assert_controls_drawn(&state, &["markdown-preview-toggle"])?;
    app.shutdown()
}

/// The preview renders the Markdown instead of showing its syntax, and offers no undo while
/// the source is hidden.
pub fn the_preview_renders_the_markdown() -> Result<()> {
    let (mut app, _) = readme_after_source(WIDE)?;
    let state = app.viewer().preview()?;
    let text = state["preview_text"].as_str().context("preview text")?;
    ensure!(
        text.contains("Fixture") && text.contains("Code | Read and edit") && !text.contains("# "),
        "preview shows Markdown syntax instead of rendering it: {text}"
    );
    ensure!(
        control_enabled(&state, "editor-undo") != Some(true),
        "undo is offered while the source is hidden"
    );
    app.shutdown()
}

/// The preview is on screen and drawn as reviewed at `viewport`.
pub fn the_preview_is_drawn_at(viewport: Viewport) -> Result<()> {
    let (mut app, _) = readme_after_source(viewport)?;
    let state = app.viewer().preview()?;
    assert_controls_drawn(&state, &["markdown-preview"])?;
    assert_screen(
        &mut app,
        &state,
        &format!("markdown-preview-{}", viewport.0),
    )?;
    app.shutdown()
}

/// A theme chosen in Settings while previewing redraws the preview in it.
pub fn the_preview_follows_the_theme() -> Result<()> {
    let (mut app, _) = readme_after_source(WIDE)?;
    app.viewer().preview()?;
    app.title_bar().open_settings()?;
    app.settings().choose_theme("gruvbox_light")?;
    app.settings().close()?;
    let state = app.wait_for("preview again", |state| state["previewing"] == true)?;
    assert_screen(&mut app, &state, "markdown-preview-light-1280")?;
    app.shutdown()
}

/// Turning the preview off and on again leaves it on, and the next run remembers it.
pub fn the_preview_choice_is_remembered() -> Result<()> {
    let (mut app, _) = readme_after_source(WIDE)?;
    app.viewer().preview()?;
    app.viewer().show_source()?;
    app.viewer().preview()?;
    app.shutdown()?;
    let saved = app.saved_settings()?;
    ensure!(
        saved["markdown_preview"] == true,
        "the preview choice was not remembered: {saved}"
    );
    Ok(())
}
