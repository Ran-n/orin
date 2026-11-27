// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/22 00:27:57.539302
//+ Revised: 	2026/11/26 15:30:42.752136
// -----------------------------------------------------------------------------

//! Quitting promptly at any moment, including while the project's shell is still starting.

use super::driver::AppDriver;
use anyhow::{Result, ensure};
use std::time::{Duration, Instant};

/// A quit should take under 2 s; the test allows more so a loaded machine doesn't fail it.
const QUIT_LIMIT: Duration = Duration::from_secs(5);

/// The project opens and its shell starts; quitting straight away still exits within the limit.
pub fn quit_while_the_shell_starts_exits_promptly() -> Result<()> {
    let mut app = AppDriver::start()?;
    // The window is drawn before the project has loaded and its shell is asked for: without this
    // wait the quit could come before there is any shell to stop.
    app.wait_for("the project's shell to start", |state| {
        state["terminal"]["starting"] == true || state["terminal"]["running"] == true
    })?;
    let started = Instant::now();
    app.shutdown()?;
    let took = started.elapsed();
    tracing::info!(?took, "quit while the shell starts");
    ensure!(
        took < QUIT_LIMIT,
        "quitting took {took:?}, limit {QUIT_LIMIT:?}"
    );
    Ok(())
}
