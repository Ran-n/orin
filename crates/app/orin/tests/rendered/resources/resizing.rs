// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/22 02:07:21.892079
//+ Revised: 	2026/11/23 16:31:37.713906
// -----------------------------------------------------------------------------

//! Resizing beside a long Markdown preview: dragging the divider between the file listing and the
//! documents costs no more CPU beside a long file than beside a short one, because the preview lays
//! out only the blocks on screen. Each reading holds the divider and sweeps it back and forth for
//! a fixed time, as a person dragging does, and reads the app's own CPU time over the sweep. The
//! short file fills the screen with the same blocks, so only the length differs; the two alternate,
//! and each side's median counts.
//!
//! Doesn't own: the limits (`budgets.rs`) or the release check (`release.rs`).

use std::{
    fs, thread,
    time::{Duration, Instant},
};

use anyhow::{Result, ensure};
use serde_json::Value;
use windows::Win32::{
    Foundation::WPARAM,
    UI::WindowsAndMessaging::{PostMessageW, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE},
};

use super::{
    budgets::{check, median},
    release::{is_release_build, skip_debug_build},
    sample,
};
use crate::rendered::{driver::AppDriver, layout_flow::region_width, state::has_control};

const RESIZE_CPU: &str = "resize_beside_a_long_preview";
/// How long one sweep holds the divider.
const SWEEP: Duration = Duration::from_secs(3);
/// A pointer move this often: faster than the display redraws, so every frame has one.
const MOVE_EVERY: Duration = Duration::from_millis(8);
/// How far the sweep moves the divider each way, in logical pixels, and by how much per move.
const SWEEP_REACH: f64 = 120.0;
const SWEEP_STEP: f64 = 6.0;
/// Readings on each side; the median of an odd count is one reading.
const RUNS: usize = 3;
/// The long file may cost at most this many times the short one's CPU: a preview that lays out
/// every block costs several times more for a file of this length.
const LONG_FILE_RATIO: f64 = 1.5;
/// Sections in the long file: each a heading, a paragraph, a list and a code block, so about
/// 2,400 lines, three times the length of a large TODO file.
const SECTIONS: usize = 200;
const LONG_FILE: &str = "LONG.md";
/// Enough of the same sections to fill the screen, at about 250 px each.
const SHORT_SECTIONS: usize = 8;
const SHORT_FILE: &str = "SHORT.md";
const DIVIDER: &str = "divider-review-documents";
/// Wide enough for the divider to travel its whole sweep both ways.
const WIDTH: u32 = 1600;

/// Dragging the documents' divider costs about the same beside a long preview as a short one.
pub fn resize_beside_a_long_preview_within_budget() -> Result<()> {
    let mut app = AppDriver::start()?;
    if !is_release_build(&mut app)? {
        return skip_debug_build(RESIZE_CPU);
    }
    app.resize(WIDTH, 800)?;
    fs::write(app.fixture_file(LONG_FILE), markdown(SECTIONS))?;
    fs::write(app.fixture_file(SHORT_FILE), markdown(SHORT_SECTIONS))?;
    ensure_divider_travels(&mut app)?;
    let (mut short, mut long) = (Vec::with_capacity(RUNS), Vec::with_capacity(RUNS));
    for _ in 0..RUNS {
        short.push(sweep_cpu(&mut app, SHORT_FILE)?);
        long.push(sweep_cpu(&mut app, LONG_FILE)?);
    }
    app.ensure_running()?;
    tracing::info!(?short, ?long, "CPU seconds per resize sweep");
    let short = median(&mut short)?;
    check(RESIZE_CPU, median(&mut long)?, short * LONG_FILE_RATIO)
}

/// The sweep's ends really resize the preview: a divider that can't move would cost nothing.
fn ensure_divider_travels(app: &mut AppDriver) -> Result<()> {
    show_preview(app, SHORT_FILE)?;
    let width = |state: &Value| region_width(state, "documents").unwrap_or_default();
    for reach in [-SWEEP_REACH, SWEEP_REACH] {
        let before = width(&app.state()?);
        app.drag(DIVIDER, reach)?;
        app.wait_for("the preview resized with the divider", |state| {
            (width(state) - (before - reach)).abs() < 3.0
        })?;
    }
    Ok(())
}

/// `file`'s preview in the documents, then the CPU seconds one sweep of the divider costs.
fn sweep_cpu(app: &mut AppDriver, file: &str) -> Result<f64> {
    show_preview(app, file)?;
    let before = sample(app.child_id())?.cpu;
    sweep_divider(app)?;
    // Let the frames the last moves asked for be drawn before reading.
    thread::sleep(Duration::from_millis(300));
    Ok((sample(app.child_id())?.cpu - before).as_secs_f64())
}

/// Open `file` from the project's files and show its preview.
fn show_preview(app: &mut AppDriver, file: &str) -> Result<()> {
    let control = format!("file:{file}");
    if !has_control(&app.state()?, &control) {
        app.click("review-tab-files")?;
    }
    app.wait_for("the file listed", |state| has_control(state, &control))?;
    app.click(&control)?;
    app.wait_for("the file open", |state| {
        state["selected_file"]
            .as_str()
            .is_some_and(|open| open.ends_with(file))
            && has_control(state, "markdown-preview-toggle")
    })?;
    if !has_control(&app.state()?, "markdown-preview") {
        app.click("markdown-preview-toggle")?;
    }
    app.wait_for("the preview", |state| {
        has_control(state, "markdown-preview")
    })?;
    // The first frames lay out and colour the file; the sweep measures only the resizing.
    thread::sleep(Duration::from_secs(1));
    Ok(())
}

/// Hold the divider and move it back and forth for [`SWEEP`], then let it go where it started.
fn sweep_divider(app: &mut AppDriver) -> Result<()> {
    let (x, y) = app.control_center(DIVIDER)?;
    let window = &app.window;
    let post = |message, buttons: usize, at: f64| unsafe {
        PostMessageW(
            Some(window.handle),
            message,
            WPARAM(buttons),
            window.coordinate(at, y),
        )
    };
    post(WM_LBUTTONDOWN, 1, x)?;
    let started = Instant::now();
    let (mut offset, mut step): (f64, f64) = (0.0, -SWEEP_STEP);
    while started.elapsed() < SWEEP {
        if offset.abs() >= SWEEP_REACH {
            step = -step;
        }
        offset += step;
        post(WM_MOUSEMOVE, 1, x + offset)?;
        thread::sleep(MOVE_EVERY);
    }
    post(WM_MOUSEMOVE, 1, x)?;
    post(WM_LBUTTONUP, 0, x)?;
    ensure!(app.state()?.is_object(), "the app stopped answering");
    Ok(())
}

/// A Markdown file of `sections` sections, each with every common kind of block.
fn markdown(sections: usize) -> String {
    (0..sections)
        .map(|section| {
            format!(
                "## Section {section}\n\nA paragraph long enough to wrap across the preview's \
                 width, with **bold**, *soft* and `inline code`, so each line is shaped and \
                 wrapped again as the review changes width.\n\n- First point\n- Second point \
                 with a [link](README.md)\n- Third point\n\n```rust\nfn section_{section}() \
                 -> usize {{\n    {section}\n}}\n```\n\n"
            )
        })
        .collect()
}
