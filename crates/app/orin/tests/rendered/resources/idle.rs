// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 17:01:49.827704
//+ Revised: 	2026/11/26 10:09:43.155710
// -----------------------------------------------------------------------------

//! Idle CPU and idle private bytes of the release app (`docs/design-decisions.md`,
//! row 8).
//! The app opens its fixture project with the terminal at a prompt and no agent running, cloaked as
//! every driven run is. Idle CPU is the median of three fresh runs of Orin, each measured 15 s after
//! 8 s of settling, interleaved with the same runs of the empty window (`baseline.rs`).
//!
//! Doesn't own: the limits (`budgets.rs`) or the release check (`release.rs`).

use std::{
    path::Path,
    thread,
    time::{Duration, Instant},
};

use anyhow::Result;

use super::{
    baseline::{self, EmptyWindow},
    budgets::{Bytes, IDLE_CPU_MARGIN, IDLE_MEMORY_LIMIT, Percent, check, median},
    release::{is_release_build, skip_debug_build},
    sample,
};
use crate::rendered::driver::AppDriver;

const IDLE_CPU: &str = "idle_cpu";
const IDLE_MEMORY: &str = "idle_memory";
/// Time for start-up work (the first frames, the project scan) to finish before a reading.
const SETTLE: Duration = Duration::from_secs(8);
/// The length of one CPU reading, long enough to cover several of
/// GPUI's idle wake-ups.
const WINDOW: Duration = Duration::from_secs(15);
/// Fresh runs on each side. The median of an odd count is one run's figure.
const RUNS: usize = 3;

/// Orin, idle, costs no more CPU than the empty window plus `IDLE_CPU_MARGIN`.
pub fn idle_cpu_within_budget() -> Result<()> {
    let baseline_binary = baseline::binary()?;
    let mut baseline_runs = Vec::with_capacity(RUNS);
    let mut orin_runs = Vec::with_capacity(RUNS);
    for _ in 0..RUNS {
        let Some(orin) = orin_run()? else {
            return skip_debug_build(IDLE_CPU);
        };
        orin_runs.push(orin);
        baseline_runs.push(baseline_run(&baseline_binary)?);
    }
    let baseline = median(&mut baseline_runs)?;
    let measured = median(&mut orin_runs)?;
    tracing::info!(
        ?baseline_runs,
        ?orin_runs,
        "idle CPU runs, percent of one core"
    );
    check(
        IDLE_CPU,
        Percent(measured),
        Percent(baseline + IDLE_CPU_MARGIN.0),
    )
}

/// Orin, idle, holds under `IDLE_MEMORY_LIMIT` of private bytes: the median of fresh apps, as the
/// limit was set.
pub fn idle_memory_within_budget() -> Result<()> {
    let mut runs = Vec::with_capacity(MEMORY_RUNS);
    for _ in 0..MEMORY_RUNS {
        let Some(bytes) = memory_run()? else {
            return skip_debug_build(IDLE_MEMORY);
        };
        runs.push(bytes);
    }
    tracing::info!(?runs, "idle memory runs, private bytes");
    let measured = median(&mut runs)?;
    check(IDLE_MEMORY, Bytes(measured as u64), IDLE_MEMORY_LIMIT)
}

/// Fresh apps the idle memory is read in; the median of an odd count is one run's figure.
const MEMORY_RUNS: usize = 5;

/// One fresh app's private bytes once idle with its terminal at a prompt. `None` when the app is a
/// debug build.
fn memory_run() -> Result<Option<f64>> {
    let mut app = AppDriver::start()?;
    if !is_release_build(&mut app)? {
        return Ok(None);
    }
    app.press("ctrl-`")?;
    thread::sleep(SETTLE);
    let usage = sample(app.child_id())?;
    app.ensure_running()?;
    Ok(Some(usage.private_bytes as f64))
}

/// One run of Orin: a fresh app with its terminal at a prompt. `None` when the app is a debug build.
fn orin_run() -> Result<Option<f64>> {
    let mut app = AppDriver::start()?;
    if !is_release_build(&mut app)? {
        return Ok(None);
    }
    app.press("ctrl-`")?;
    let percent = idle_cpu_percent(app.child_id())?;
    app.ensure_running()?;
    Ok(Some(percent.0))
}

/// One run of the empty window: a fresh cloaked window, measured the same way as Orin.
fn baseline_run(binary: &Path) -> Result<f64> {
    let mut window = EmptyWindow::start(binary)?;
    let percent = idle_cpu_percent(window.pid())?;
    window.ensure_running()?;
    Ok(percent.0)
}

/// The CPU one process uses while idle, as a share of one core, over `WINDOW` after `SETTLE`.
fn idle_cpu_percent(pid: u32) -> Result<Percent> {
    thread::sleep(SETTLE);
    let before = sample(pid)?;
    let started = Instant::now();
    thread::sleep(WINDOW);
    let after = sample(pid)?;
    Ok(Percent::of_one_core(
        after.cpu.saturating_sub(before.cpu),
        started.elapsed(),
    ))
}
