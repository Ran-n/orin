// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 02:14:24.544560
//+ Revised: 	2026/11/18 20:07:52.392459
// -----------------------------------------------------------------------------

//! Colouring code never stalls the window: while a long Rust file and the first Markdown file
//! open and their grammars compile, the window keeps answering within 50 ms (release build).

use super::driver::AppDriver;
use anyhow::{Result, bail};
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
/// How many times Orin is started, until it answers in time throughout. Colouring that runs while
/// painting is slow every time; a machine kept busy by other builds holds up one answer now and then.
const STARTS: usize = 3;

fn has_control(state: &Value, id: &str) -> bool {
    state["controls"]
        .as_array()
        .is_some_and(|controls| controls.iter().any(|control| control["id"] == id))
}

/// How the window answered while a file opened.
enum Answering {
    InTime,
    Late(String),
}

/// Ask for the state over and over for [`WATCH`]: in time when the slowest answer is within the limit.
fn keeps_answering(app: &mut AppDriver, what: &str) -> Result<Answering> {
    let started = Instant::now();
    let mut slowest = Duration::ZERO;
    while started.elapsed() < WATCH {
        let asked = Instant::now();
        app.state()?;
        slowest = slowest.max(asked.elapsed());
    }
    if slowest <= ANSWER_LIMIT {
        return Ok(Answering::InTime);
    }
    let late = format!("the window took {slowest:?} to answer while {what} opened");
    eprintln!("{late}");
    Ok(Answering::Late(late))
}

fn long_rust_source() -> String {
    (0..LINES)
        .map(|index| format!("fn function_{index}() -> u64 {{ let value = {index}; value * 2 }} // line {index}\n"))
        .collect()
}

pub fn opening_files_keeps_the_window_answering() -> Result<()> {
    let mut late = Vec::new();
    for _ in 0..STARTS {
        match opened_files_answering()? {
            Answering::InTime => return Ok(()),
            Answering::Late(why) => late.push(why),
        }
    }
    bail!("late in every one of {STARTS} starts: {}", late.join("; "))
}

/// Open the files in a fresh start, whose grammars aren't compiled yet.
fn opened_files_answering() -> Result<Answering> {
    let mut app = AppDriver::start()?;
    fs::write(app.fixture_file(LONG_FILE), long_rust_source())?;
    app.click("folder:src")?;
    app.wait_for("the long file listed", |state| {
        has_control(state, &format!("file:{LONG_FILE}"))
    })?;
    app.click(&format!("file:{LONG_FILE}"))?;
    let rust = keeps_answering(&mut app, "a 5,000-line Rust file")?;
    app.wait_for("the long file shown", |state| {
        state["editor_text"]
            .as_str()
            .is_some_and(|text| text.contains("function_4999"))
    })?;
    app.click("file:README.md")?;
    let markdown = keeps_answering(&mut app, "the first Markdown file")?;
    app.shutdown()?;
    Ok(match rust {
        Answering::InTime => markdown,
        late => late,
    })
}
