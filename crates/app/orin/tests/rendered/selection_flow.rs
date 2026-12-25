/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/25 18:41:28.738547
+ Revised: 	2026/12/24 20:54:49.295083
*/

//! Selected blank lines in the editor, which hold no character to highlight, are seen selected, on a
//! dark ground and on a light one.

use super::driver::AppDriver;
use anyhow::{Context, Result, ensure};
use image::RgbImage;
use serde_json::Value;
use std::{fs, ops::Range};

const BLANK_FILE: &str = "src/blank.rs";
/// Enough for lines between the first and the last, whose own highlight moves with the caret.
const BLANK_LINES: &str = "\n\n\n\n\n\n\n\n";
/// The least height of the rows that change, one under the other, for every line to be among them.
const LEAST_HEIGHT: usize = 100;

pub fn selected_blank_lines_are_seen() -> Result<()> {
    let mut app = AppDriver::start()?;
    fs::write(app.fixture_file(BLANK_FILE), BLANK_LINES)?;
    app.click("folder:src")?;
    app.wait_for("the blank file listed", |state| {
        super::state::has_control(state, &format!("file:{BLANK_FILE}"))
    })?;
    app.click(&format!("file:{BLANK_FILE}"))?;
    app.wait_for("the blank file shown", |state| {
        state["editor_text"] == BLANK_LINES
    })?;
    the_selection_shows(&mut app)?;
    app.title_bar().open_settings()?;
    app.settings().choose_theme("gruvbox_light")?;
    app.settings().close()?;
    app.wait_for("the blank file again", |state| {
        state["editor_text"] == BLANK_LINES
    })?;
    the_selection_shows(&mut app)?;
    app.shutdown()
}

/// Selecting everything changes the pixels of every blank line, not only the first and the last.
fn the_selection_shows(app: &mut AppDriver) -> Result<()> {
    app.editor().go_to_start()?;
    let before = app.capture_settled()?;
    app.editor().press("ctrl-a")?;
    let after = app.capture_settled()?;
    let state = app.state()?;
    let tallest = tallest_change(&before, &after, &editor_area(&state, &after)?);
    if tallest < LEAST_HEIGHT {
        super::snapshots::keep("blank-lines-before", &before);
        super::snapshots::keep("blank-lines-selected", &after);
    }
    ensure!(
        tallest >= LEAST_HEIGHT,
        "the selected blank lines aren't seen: the tallest change is {tallest} pixels"
    );
    Ok(())
}

/// The editor's columns and rows of pixels.
struct Area {
    columns: Range<u32>,
    rows: Range<u32>,
}

fn editor_area(state: &Value, image: &RgbImage) -> Result<Area> {
    let scale =
        f64::from(image.width()) / state["window_width"].as_f64().context("window width")?;
    let editor = state["controls"]
        .as_array()
        .and_then(|controls| controls.iter().find(|found| found["id"] == "editor-input"))
        .context("the editor's control")?;
    let side = |name: &str| (editor[name].as_f64().unwrap_or_default() * scale) as u32;
    Ok(Area {
        columns: side("x")..(side("x") + side("width")).min(image.width()),
        rows: side("y")..(side("y") + side("height")).min(image.height()),
    })
}

/// How many rows of `area`, one under the other, have a pixel that changed.
fn tallest_change(before: &RgbImage, after: &RgbImage, area: &Area) -> usize {
    let changed = |row: u32| {
        area.columns
            .clone()
            .any(|column| before.get_pixel(column, row) != after.get_pixel(column, row))
    };
    let rows: Vec<bool> = area.rows.clone().map(changed).collect();
    rows.split(|changed| !changed)
        .map(<[bool]>::len)
        .max()
        .unwrap_or_default()
}
