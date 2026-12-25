/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 12:38:11.684645
+ Revised: 	2026/12/24 16:51:53.710660
*/

//! A diff far longer than the screen: the window keeps answering, the rows keep their colours,
//! and the wheel reaches the last line.

use super::{driver::AppDriver, state::*};
use anyhow::{Result, ensure};
use image::RgbImage;
use serde_json::Value;
use std::{
    fs,
    process::Command,
    time::{Duration, Instant},
};

/// A virtual display turns the wheel one notch at a time, on a processor that also draws every frame:
/// a tenth of the lines keeps the way to the last one under a few minutes.
const LINES: usize = if cfg!(target_os = "linux") {
    5_000
} else {
    50_000
};
/// Gruvbox Dark's grounds for added and removed lines (`added_surface`, `removed_surface`).
const ADDED_SURFACE: [u8; 3] = [0x26, 0x2a, 0x17];
const REMOVED_SURFACE: [u8; 3] = [0x2c, 0x1a, 0x1a];
/// Rows drawn with a ground: a few rows' worth of pixels, not a stray one.
const COLOURED_PIXELS: usize = 2_000;
const ANSWER_WITHIN: Duration = Duration::from_secs(1);

/// Stage `LINES` lines, then change every other one, so the unstaged diff is `LINES` long
/// in both colours.
fn write_large_change(app: &AppDriver) -> Result<()> {
    let path = app.fixture_file("large.txt");
    let staged: String = (0..LINES).map(|line| format!("line {line}\n")).collect();
    fs::write(&path, staged)?;
    let status = Command::new("git")
        .current_dir(app.fixture_file(""))
        .args(["add", "large.txt"])
        .status()?;
    ensure!(status.success(), "staging the large file failed");
    let changed: String = (0..LINES)
        .map(|line| match line % 2 {
            0 => format!("changed {line}\n"),
            _ => format!("line {line}\n"),
        })
        .collect();
    fs::write(&path, changed)?;
    Ok(())
}

fn pixels_of(image: &RgbImage, rgb: [u8; 3]) -> usize {
    image.pixels().filter(|pixel| pixel.0 == rgb).count()
}

fn at_the_last_line(state: &Value) -> bool {
    let diff = &state["diff"];
    let (scrolled, end) = (diff["scrolled"].as_f64(), diff["scrollable"].as_f64());
    scrolled
        .zip(end)
        .is_some_and(|(scrolled, end)| end > 0.0 && scrolled >= end - 0.5)
}

/// Turn the wheel a part at a time until the last line shows: a notch passes several lines, so the
/// later parts are seldom needed, and each takes seconds where the processor draws.
fn scroll_to_the_end(app: &mut AppDriver) -> Result<Value> {
    const PARTS: usize = 20;
    for _ in 0..PARTS {
        app.scroll_below("view-unstaged", 200.0, -i32::try_from(LINES / PARTS)?)?;
        if at_the_last_line(&app.state()?) {
            break;
        }
    }
    app.wait_for("scrolled to the last line", at_the_last_line)
}

/// Every state request is answered quickly while the diff is on screen.
fn assert_responsive(app: &mut AppDriver) -> Result<()> {
    for _ in 0..5 {
        let started = Instant::now();
        app.state()?;
        let took = started.elapsed();
        ensure!(took < ANSWER_WITHIN, "the window took {took:?} to answer");
    }
    Ok(())
}

pub fn large_diff_scrolls_to_its_last_line_and_keeps_its_colours() -> Result<()> {
    let mut app = AppDriver::start()?;
    write_large_change(&app)?;
    app.wait_for("the large file listed", |state| {
        has_control(state, "file:large.txt")
    })?;
    app.click("file:large.txt")?;
    app.wait_for("the large file opened", |state| {
        state["selected_file"] == "large.txt"
    })?;
    app.click("view-unstaged")?;
    app.wait_for("the whole diff", |state| {
        state["diff"]["lines"].as_u64() >= Some(LINES as u64)
    })?;
    assert_responsive(&mut app)?;
    let capture = app.capture_settled()?;
    for (name, ground) in [("added", ADDED_SURFACE), ("removed", REMOVED_SURFACE)] {
        let count = pixels_of(&capture, ground);
        ensure!(
            count >= COLOURED_PIXELS,
            "only {count} pixels of {name} rows"
        );
    }
    let state = scroll_to_the_end(&mut app)?;
    ensure!(
        state["diff"]["scrollable"].as_f64() > Some(LINES as f64 * 2.0),
        "{state}"
    );
    assert_responsive(&mut app)?;
    app.shutdown()
}
