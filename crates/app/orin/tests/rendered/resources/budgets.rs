// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 17:01:48.938063
//+ Revised: 	2026/11/26 10:09:43.098289
// -----------------------------------------------------------------------------

//! The resource budgets (`docs/design-decisions.md`, row 8) and how a reading is judged against them: the limits with
//! their sources, the units they are written in, the BUDGET line the owner collects, and the median
//! over a test's runs. Each limit is the figure measured on 2026-11-26, with the margin
//! each constant's comment gives.
//!
//! Doesn't own: taking the readings (`resources.rs`, `idle.rs`, `startup.rs`, `streaming.rs`) or the
//! release check (`release.rs`).

use std::{
    fmt::{self, Display, Formatter},
    io::{self, Write},
    sync::Once,
    time::Duration,
};

use anyhow::{Result, ensure};

const MIB: u64 = 1024 * 1024;

/// Idle private bytes. Rule: the median of five runs on
/// 2026-11-26 (112.0 MiB) plus 20%, rounded up to 10 MB, under the 150 MB ceiling.
pub const IDLE_MEMORY_LIMIT: Bytes = Bytes(140 * MIB);

/// Start-up, to the first drawn workspace. Rule: the median
/// of five runs on 2026-11-26 (0.617 s) plus 50%.
pub const STARTUP_LIMIT: Seconds = Seconds(Duration::from_millis(930));

/// CPU of a streaming agent. Rule: under 15% of one core while the
/// fixture streams (11.6% on 2026-11-26, with the conversation drawn as a virtual list). Only the
/// `agent-fixture` build has the streaming test that reads it.
#[cfg(feature = "agent-fixture")]
pub const STREAMING_CPU_LIMIT: Percent = Percent(15.0);

/// Memory growth while a streaming agent streams. Rule: no more than 50 MiB over 2,000 streamed
/// lines (7.3 MiB on 2026-11-26). Only the `agent-fixture` build has the streaming test that reads it.
#[cfg(feature = "agent-fixture")]
pub const STREAMING_MEMORY_GROWTH_LIMIT: Bytes = Bytes(50 * MIB);

/// Idle CPU above the empty-window baseline. Rule: within 0.5% of
/// one core of the empty GPUI window (`baseline.rs`). The idle limit is the baseline's median plus
/// this margin, so it follows the machine and GPUI rather than Orin.
pub const IDLE_CPU_MARGIN: Percent = Percent(0.5);

/// Opening a 1,000-line Rust file: from the click to the text shown. Rule: the median of five runs
/// on 2026-11-26 (0.021 s, timed from the click itself) plus 50%.
pub const OPEN_FILE_LIMIT: Seconds = Seconds(Duration::from_millis(32));

/// A share of one CPU core, in percent.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Percent(pub f64);

impl Percent {
    /// The share of one core that `cpu` time took over `wall` time.
    pub fn of_one_core(cpu: Duration, wall: Duration) -> Self {
        Self(cpu.as_secs_f64() / wall.as_secs_f64() * 100.0)
    }
}

impl Display for Percent {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:.2}%", self.0)
    }
}

/// A count of bytes, shown in MiB.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Bytes(pub u64);

impl Display for Bytes {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:.1}MiB", self.0 as f64 / MIB as f64)
    }
}

/// A duration, shown in seconds.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Seconds(pub Duration);

impl Display for Seconds {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:.3}s", self.0.as_secs_f64())
    }
}

/// Logs a reading, writes its BUDGET line for the owner to collect, and fails when it is over its
/// limit. The line goes straight to stderr, which the test harness doesn't capture, so it shows
/// without `--nocapture`.
pub fn check<T: PartialOrd + Display>(name: &str, measured: T, limit: T) -> Result<()> {
    install_logging();
    tracing::info!(budget = name, measured = %measured, limit = %limit, "budget reading");
    writeln!(
        io::stderr().lock(),
        "BUDGET {name} measured={measured} limit={limit}"
    )?;
    judge(name, measured, limit)
}

/// Whether `measured` is within `limit`. The error names the budget and both figures.
pub fn judge<T: PartialOrd + Display>(name: &str, measured: T, limit: T) -> Result<()> {
    ensure!(
        measured <= limit,
        "{name}: measured {measured}, limit {limit}"
    );
    Ok(())
}

/// The middle of a test's runs, for the odd number of runs the budgets use. Sorts `runs` in place.
pub fn median(runs: &mut [f64]) -> Result<f64> {
    ensure!(!runs.is_empty(), "there are no runs to take a median of");
    runs.sort_by(f64::total_cmp);
    Ok(runs[runs.len() / 2])
}

/// Sends the budget tests' `tracing` events to stderr at info level. A subscriber installed earlier
/// stays in place: the BUDGET line does not depend on it.
pub fn install_logging() {
    static LOGGING: Once = Once::new();
    LOGGING.call_once(|| {
        let _ = tracing_subscriber::fmt()
            .with_writer(io::stderr)
            .with_ansi(false)
            .with_max_level(tracing::Level::INFO)
            .try_init();
    });
}
