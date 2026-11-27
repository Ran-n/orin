// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 17:01:49.237985
//+ Revised: 	2026/11/23 11:00:24.847360
// -----------------------------------------------------------------------------

//! The release-only guard of the budget tests (`docs/design-decisions.md`, row 8): debug numbers mean nothing, so a
//! budget test measures only a release build. The app reports which it is in `state()`
//! (`debug_build`). A debug build skips the test with a line that names the release binary to use.
//!
//! Doesn't own: the limits (`budgets.rs`) or the driver (`driver/`).

use std::io::{self, Write};

use anyhow::{Context, Result};

use super::budgets::install_logging;
use crate::rendered::driver::AppDriver;

/// Whether the app under test is a release build, as its `state()` reports it.
pub fn is_release_build(app: &mut AppDriver) -> Result<bool> {
    let debug = app.state()?["debug_build"]
        .as_bool()
        .context("the app's state has no debug_build flag: rebuild the app the tests start")?;
    Ok(!debug)
}

/// Reports a skipped budget test on stderr and in the log, then lets the test pass. The skip line is
/// what the owner must look for, so it says which binary to run instead.
pub fn skip_debug_build(budget: &str) -> Result<()> {
    install_logging();
    tracing::warn!(
        budget,
        "budget test skipped: the app under test is a debug build"
    );
    writeln!(
        io::stderr().lock(),
        "SKIPPED {budget}: the app under test is a debug build. Run the release binary with \
         ORIN_TEST_BINARY=target/release/orin.exe (docs/development.md, Tests)"
    )?;
    Ok(())
}
