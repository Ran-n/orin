// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 02:14:24.544560
//+ Revised: 	2026/11/18 20:07:52.392459
// -----------------------------------------------------------------------------

//! Colouring code never stalls the window: while a long Rust file and the first Markdown file
//! open and their grammars compile, the window keeps answering within 50 ms (release build).

use super::driver::AppDriver;
use anyhow::{Result, ensure};
use serde_json::Value;
use std::{
    fs,
    time::{Duration, Instant},
};

const LONG_FILE: &str = "src/long.rs";
const LINES: usize = 5_000;
/// The longest the window may take to answer while a file opens: 50 ms in a release build. A
/// debug build lays out 5,000 lines in about 250 ms, so it gets 500 ms, which still fails at
/// once if colouring runs while painting (seconds in a debug build).
const ANSWER_LIMIT: Duration = if cfg!(debug_assertions) {
    Duration::from_millis(500)
} else {
    Duration::from_millis(50)
};
/// How long the window is watched after a file is opened.
const WATCH: Duration = Duration::from_millis(1_500);

fn has_control(state: &Value, id: &str) -> bool {
    state["controls"]
        .as_array()
        .is_some_and(|controls| controls.iter().any(|control| control["id"] == id))
}

/// Ask for the state over and over for [`WATCH`]; the slowest answer must be within the limit.
fn keeps_answering(app: &mut AppDriver, what: &str) -> Result<()> {
    let started = Instant::now();
    let mut slowest = Duration::ZERO;
    while started.elapsed() < WATCH {
        let asked = Instant::now();
        app.state()?;
        slowest = slowest.max(asked.elapsed());
    }
    ensure!(
        slowest <= ANSWER_LIMIT,
        "the window took {slowest:?} to answer while {what} opened"
    );
    Ok(())
}

fn long_rust_source() -> String {
    (0..LINES)
        .map(|index| format!("fn function_{index}() -> u64 {{ let value = {index}; value * 2 }} // line {index}\n"))
        .collect()
}

pub fn opening_files_keeps_the_window_answering() -> Result<()> {
    let mut app = AppDriver::start()?;
    fs::write(app.fixture_file(LONG_FILE), long_rust_source())?;
    app.click("folder:src")?;
    app.wait_for("the long file listed", |state| {
        has_control(state, &format!("file:{LONG_FILE}"))
    })?;
    app.click(&format!("file:{LONG_FILE}"))?;
    keeps_answering(&mut app, "a 5,000-line Rust file")?;
    app.wait_for("the long file shown", |state| {
        state["editor_text"]
            .as_str()
            .is_some_and(|text| text.contains("function_4999"))
    })?;
    app.click("file:README.md")?;
    keeps_answering(&mut app, "the first Markdown file")?;
    app.shutdown()
}
