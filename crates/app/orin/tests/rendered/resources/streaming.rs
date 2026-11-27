// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 17:01:50.453863
//+ Revised: 	2026/11/23 11:00:24.692439
// -----------------------------------------------------------------------------

//! CPU and memory of the release app while one agent streams (`docs/design-decisions.md`,
//! row 8).
//! The fixture agent answers one prompt with `STREAMED_LINES` lines, one frame each, `STREAM_PACE`
//! apart (a burst would measure how fast Orin catches up, not what streaming costs). Orin's process
//! is read from the prompt until the reply's last line arrives. The driver's state polls fall inside
//! that window, as they do in every driven test.
//!
//! Doesn't own: the fixture (`crates/model/agents/src/fixture/`), the agent flow (`agent_flow/`) or
//! the limits (`budgets.rs`).

use std::{
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};

use anyhow::{Context, Result};
use orin_agents::fixture::{STREAM_PACE, STREAMED_LINES};
use serde_json::Value;

use super::{
    budgets::{Bytes, Percent, STREAMING_CPU_LIMIT, STREAMING_MEMORY_GROWTH_LIMIT, check},
    release::{is_release_build, skip_debug_build},
    sample,
};
use crate::rendered::{
    agent_flow::{prompt, session, start_the_agent},
    driver::{AppDriver, Wait},
    fixture::LaunchOptions,
};

const STREAMING: &str = "streaming_agent";
const STREAMING_CPU: &str = "streaming_cpu";
const STREAMING_MEMORY: &str = "streaming_memory";
/// The fixture environment variable that picks its mode, and the mode that streams the reply.
const FIXTURE_MODE_ENV: &str = "ORIN_ACP_FIXTURE_MODE";
const STREAM_MODE: &str = "stream-paced";
const PROMPT: &str = "Stream the report.";
/// Time after the agent is ready, before the first reading, so the session's own start-up is not counted.
const SETTLE: Duration = Duration::from_secs(3);
/// The paced stream takes `STREAMED_LINES` times `STREAM_PACE`, or up to about 1.6 times that, since
/// Windows rounds short sleeps up to its 15.6 ms timer, so the wait allows four times it. A reading
/// once a second keeps the driver's own requests (each serialises the whole conversation) from
/// adding to the CPU being measured.
const STREAM_WAIT: Wait = Wait {
    within: STREAM_PACE.saturating_mul(4 * STREAMED_LINES as u32),
    every: Duration::from_secs(1),
};

/// While a fixture agent streams `STREAMED_LINES` lines, Orin uses under `STREAMING_CPU_LIMIT` of one
/// core and its memory grows by no more than `STREAMING_MEMORY_GROWTH_LIMIT`. Both are reported, even
/// when the first one fails.
pub fn streaming_agent_within_budget() -> Result<()> {
    let mut app = AppDriver::start_with(LaunchOptions {
        open_project: true,
        agent_program: Some(PathBuf::from(env!("CARGO_BIN_EXE_orin-test-agent"))),
        env: vec![(FIXTURE_MODE_ENV.to_owned(), STREAM_MODE.to_owned())],
        ..LaunchOptions::default()
    })?;
    if !is_release_build(&mut app)? {
        return skip_debug_build(STREAMING);
    }
    start_the_agent(&mut app).context(
        "the streaming budget needs the release app built with the test agent:          cargo build --release --bin orin --features agent-fixture",
    )?;
    thread::sleep(SETTLE);
    let before = sample(app.child_id())?;
    let started = Instant::now();
    prompt(&mut app, PROMPT)?;
    app.wait_for_with(
        "the reply's last streamed line",
        STREAM_WAIT,
        streamed_to_the_end,
    )?;
    let wall = started.elapsed();
    let after = sample(app.child_id())?;
    app.ensure_running()?;
    let cpu = Percent::of_one_core(after.cpu.saturating_sub(before.cpu), wall);
    let growth = Bytes(after.private_bytes.saturating_sub(before.private_bytes));
    let cpu_verdict = check(STREAMING_CPU, cpu, STREAMING_CPU_LIMIT);
    let memory_verdict = check(STREAMING_MEMORY, growth, STREAMING_MEMORY_GROWTH_LIMIT);
    cpu_verdict.and(memory_verdict)
}

/// The reply has reached its last line and the agent is ready for the next prompt.
fn streamed_to_the_end(state: &Value) -> bool {
    let last_line = format!("line {STREAMED_LINES}");
    session(state).is_some_and(|agent| {
        agent["status"] == "Ready" && agent["messages"].to_string().contains(&last_line)
    })
}
