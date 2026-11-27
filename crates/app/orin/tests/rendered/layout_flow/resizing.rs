// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 13:47:20.206080
//+ Revised: 	2026/11/18 20:07:52.662447
// -----------------------------------------------------------------------------

//! Resizing, hiding, wide review and the drawer, and seeing them again on the next run.

use super::{assert_capture, assert_fits_every_size, assert_regions_side_by_side, region_width};
use crate::rendered::{driver::AppDriver, state::*};
use anyhow::{Result, ensure};
use serde_json::Value;

/// Drag both dividers and come back to the same widths.
fn resize_both_dividers(app: &mut AppDriver) -> Result<()> {
    app.drag("divider-agents-conversation", 40.0)?;
    app.wait_for("agents widened", |state| {
        region_width(state, "agents").is_some_and(|width| (width - 276.0).abs() < 3.0)
    })?;
    app.drag("divider-conversation-review", -40.0)?;
    let state = app.wait_for("review widened", |state| {
        region_width(state, "review").is_some_and(|width| (width - 400.0).abs() < 3.0)
    })?;
    assert_regions_side_by_side(&state, 1280.0)
}

/// Ctrl+B and Ctrl+Alt+B hide; the title-bar buttons bring the regions back.
fn hide_and_show(app: &mut AppDriver) -> Result<()> {
    app.press("ctrl-b")?;
    let state = app.wait_for("agents hidden", |state| {
        !has_control(state, "region-agents")
    })?;
    assert_regions_side_by_side(&state, 1280.0)?;
    app.click("toggle-agents")?;
    app.wait_for("agents back", |state| has_control(state, "region-agents"))?;
    app.press("ctrl-alt-b")?;
    app.wait_for("review hidden", |state| {
        !has_control(state, "region-review")
    })?;
    app.click("toggle-review")?;
    app.wait_for("review back", |state| has_control(state, "region-review"))?;
    Ok(())
}

pub fn layout_resizes_hides_and_restores_between_runs() -> Result<()> {
    let mut app = AppDriver::start()?;
    // Gruvbox Dark here; the restored run below checks Orin Light.
    assert_fits_every_size(&mut app)?;
    resize_both_dividers(&mut app)?;
    hide_and_show(&mut app)?;
    wide_review(&mut app)?;
    open_and_resize_drawer(&mut app)?;
    app.shutdown()?;
    assert_restored(&app.saved_settings()?)
}

/// Wide review gives the conversation's width to the review; again gives it back.
fn wide_review(app: &mut AppDriver) -> Result<()> {
    // A file open in the review is what the extra width is for.
    app.click("file:README.md")?;
    app.wait_for("README open", |state| state["editor_text"].is_string())?;
    app.press("ctrl-shift-enter")?;
    let state = app.wait_for("wide review", |state| {
        state["layout"]["review_wide"] == true
    })?;
    ensure!(
        !has_control(&state, "region-conversation"),
        "the conversation stays in wide review"
    );
    assert_regions_side_by_side(&state, 1280.0)?;
    assert_capture(app, &state, "layout-wide-review-1280")?;
    app.click("review-wide")?;
    app.wait_for("conversation back", |state| {
        has_control(state, "region-conversation")
    })?;
    Ok(())
}

fn open_and_resize_drawer(app: &mut AppDriver) -> Result<()> {
    // Ctrl+` opens the terminal (a column by default) with the shell focused: typing reaches it.
    app.press("ctrl-`")?;
    app.wait_for("terminal open", |state| {
        has_control(state, "region-terminal")
    })?;
    app.window.type_text("echo drawer-focus")?;
    app.window.enter()?;
    app.wait_for("typed into the shell", |state| {
        state["terminal"]["output"]
            .as_str()
            .is_some_and(|output| output.contains("drawer-focus"))
    })?;
    // Its menu docks it at the bottom, as a drawer that grows from its top edge.
    app.click("region-menu-terminal")?;
    app.wait_for("terminal menu", |state| {
        has_control(state, "region-menu-dock")
    })?;
    app.click("region-menu-dock")?;
    app.wait_for("drawer", |state| has_control(state, "divider-drawer"))?;
    app.drag_by("divider-drawer", 0.0, -60.0)?;
    let state = app.wait_for("drawer taller", |state| {
        state["layout"]["terminal_height"]
            .as_f64()
            .is_some_and(|height| (height - 300.0).abs() < 3.0)
    })?;
    assert_capture(app, &state, "layout-terminal-open-1280")
}

/// The next run shows the widths and the drawer as they were left; it runs in Orin Light so the
/// drawer and wide review are also checked on a light ground.
fn assert_restored(saved: &Value) -> Result<()> {
    ensure!(
        saved["schema_version"] == 3,
        "settings were not saved as schema 3: {saved}"
    );
    let mut light = saved.clone();
    light["appearance"]["theme"] = "light".into();
    let mut app = AppDriver::restart_with(&light)?;
    app.resize(1280, 800)?;
    let state = app.wait_for("the layout as it was", |state| {
        region_width(state, "agents").is_some_and(|width| (width - 276.0).abs() < 3.0)
            && region_width(state, "review").is_some_and(|width| (width - 400.0).abs() < 3.0)
            && state["layout"]["terminal_open"] == true
            && state["layout"]["terminal_height"]
                .as_f64()
                .is_some_and(|height| (height - 300.0).abs() < 3.0)
            && state["terminal"]["running"] == true
    })?;
    assert_regions_side_by_side(&state, 1280.0)?;
    assert_capture(&mut app, &state, "layout-terminal-open-light-1280")?;
    assert_fits_every_size(&mut app)?;
    app.press("ctrl-`")?;
    app.click("file:README.md")?;
    app.press("ctrl-shift-enter")?;
    let state = app.wait_for("wide review in Orin Light", |state| {
        state["layout"]["review_wide"] == true
            && state["layout"]["terminal_open"] == false
            && state["editor_text"].is_string()
    })?;
    assert_capture(&mut app, &state, "layout-wide-review-light-1280")?;
    app.shutdown()
}
