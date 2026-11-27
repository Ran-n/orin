// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 17:01:50.149946
//+ Revised: 	2026/11/26 10:09:43.209700
// -----------------------------------------------------------------------------

//! Start-up of the release app (`docs/design-decisions.md`, row 8): from the process's creation to the
//! moment the driver reads its rendered workspace (the controls drawn), on the fixture project. The
//! fixture's own setup runs before the process exists, so it is not counted.
//!
//! Doesn't own: the limit (`budgets.rs`) or the release check (`release.rs`).

use anyhow::Result;

use super::{
    budgets::{STARTUP_LIMIT, Seconds, check, median},
    elapsed_since_start,
    release::{is_release_build, skip_debug_build},
};
use crate::rendered::driver::AppDriver;

const STARTUP: &str = "startup";

/// Fresh starts; the median of an odd count is one run's figure.
const RUNS: usize = 5;

/// Orin draws its workspace within `STARTUP_LIMIT` of its process starting: the median of fresh
/// starts, as the limit was set.
pub fn startup_within_budget() -> Result<()> {
    let mut runs = Vec::with_capacity(RUNS);
    for _ in 0..RUNS {
        let Some(seconds) = start_once()? else {
            return skip_debug_build(STARTUP);
        };
        runs.push(seconds);
    }
    tracing::info!(?runs, "start-up runs, seconds");
    let measured = median(&mut runs)?;
    check(
        STARTUP,
        Seconds(std::time::Duration::from_secs_f64(measured)),
        STARTUP_LIMIT,
    )
}

/// One fresh start, to the workspace drawn. `None` when the app is a debug build.
fn start_once() -> Result<Option<f64>> {
    let mut app = AppDriver::start()?;
    let elapsed = elapsed_since_start(app.child_id())?;
    if !is_release_build(&mut app)? {
        return Ok(None);
    }
    app.shutdown()?;
    Ok(Some(elapsed.as_secs_f64()))
}
