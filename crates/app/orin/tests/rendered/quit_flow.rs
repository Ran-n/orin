/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/22 00:27:57.539302
+ Revised: 	2026/12/24 15:27:16.343133
*/

//! Quitting promptly at any moment, including while the project's shell is still starting, and
//! while the engines' models are being read.

use super::driver::AppDriver;
#[cfg(feature = "agent-fixture")]
use super::driver::{ensure_ended, started_by};
#[cfg(feature = "agent-fixture")]
use anyhow::Context;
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

/// Quitting while the launch's model probes wait on engines that never answer ends their
/// adapters: no fixture this run started is left.
#[cfg(feature = "agent-fixture")]
pub fn quit_while_models_are_read_leaves_no_adapter() -> Result<()> {
    let mut options = super::agent_flow::two_engines();
    options
        .env
        .push(("ORIN_ACP_FIXTURE_MODE".into(), "silent-session".into()));
    let mut app = AppDriver::start_with(options)?;
    app.wait_for("both engines being probed", |state| {
        state["model_probes"] == 2
    })?;
    let adapters = started_by(app.child_id())?;
    ensure!(adapters.len() >= 2, "two adapters: {adapters:?}");
    let started = Instant::now();
    app.shutdown()?;
    let took = started.elapsed();
    ensure!(
        took < QUIT_LIMIT,
        "quitting took {took:?}, limit {QUIT_LIMIT:?}"
    );
    ensure_ended(&adapters).context("after quitting while the models are read")
}
