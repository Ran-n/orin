// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/22 19:50:17.525651
//+ Revised: 	2026/11/26 06:49:02.464793
// -----------------------------------------------------------------------------

//! Opening a Rust file in the release app (`docs/design-decisions.md`, row 8): from the click on
//! the file in Explorer to the window answering with its text, while colouring finishes on the
//! highlight thread. Each run opens the file in a fresh app, so no grammar is cached; the median of
//! the runs counts.
//!
//! Doesn't own: the limit (`budgets.rs`), the release check (`release.rs`), or the check that the
//! window keeps answering while a file opens (`highlight_flow.rs`).

use std::{
    fs,
    time::{Duration, Instant},
};

use anyhow::Result;

use super::{
    budgets::{OPEN_FILE_LIMIT, Seconds, check, median},
    release::{is_release_build, skip_debug_build},
};
use crate::rendered::{
    driver::{AppDriver, Wait},
    state::has_control,
};

const OPEN_FILE: &str = "open_rust_file";
const FILE: &str = "src/budget.rs";
/// A large hand-written source file: about the length of the longest files in Orin itself.
const LINES: usize = 1_000;
/// How the window is asked while the file opens: often, so the poll adds little to the figure.
const FINE_POLL: Wait = Wait {
    within: Duration::from_secs(10),
    every: Duration::from_millis(5),
};
/// Fresh apps; the median of an odd count is one run's figure.
const RUNS: usize = 5;

/// Opening a 1,000-line Rust file shows its text within `OPEN_FILE_LIMIT`.
pub fn open_rust_file_within_budget() -> Result<()> {
    let mut runs = Vec::with_capacity(RUNS);
    for _ in 0..RUNS {
        let Some(seconds) = open_once()? else {
            return skip_debug_build(OPEN_FILE);
        };
        runs.push(seconds);
    }
    tracing::info!(?runs, "open Rust file runs, seconds");
    let measured = median(&mut runs)?;
    check(
        OPEN_FILE,
        Seconds(std::time::Duration::from_secs_f64(measured)),
        OPEN_FILE_LIMIT,
    )
}

/// One fresh app: list the file, click it, and time until the window answers with its last line.
/// `None` when the app is a debug build.
fn open_once() -> Result<Option<f64>> {
    let mut app = AppDriver::start()?;
    if !is_release_build(&mut app)? {
        return Ok(None);
    }
    fs::write(app.fixture_file(FILE), rust_source())?;
    app.click("folder:src")?;
    let control = format!("file:{FILE}");
    app.wait_for("the file listed", |state| has_control(state, &control))?;
    let last = format!("function_{}", LINES - 1);
    // Timed from the click itself: the driver's own pause after a click and a coarse poll would
    // count as Orin's time.
    let (x, y) = app.control_center(&control)?;
    let clicked = Instant::now();
    app.window.click(x, y)?;
    app.wait_for_with("the file's text shown", FINE_POLL, |state| {
        state["editor_text"]
            .as_str()
            .is_some_and(|text| text.contains(&last))
    })?;
    let seconds = clicked.elapsed().as_secs_f64();
    app.shutdown()?;
    Ok(Some(seconds))
}

fn rust_source() -> String {
    (0..LINES)
        .map(|index| {
            format!(
                "pub fn function_{index}(value: u64) -> u64 {{ value * {index} }} // line {index}\n"
            )
        })
        .collect()
}
