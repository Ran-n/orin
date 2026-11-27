// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 17:01:49.534022
//+ Revised: 	2026/11/23 11:00:25.074849
// -----------------------------------------------------------------------------

//! The empty GPUI window that idle CPU is measured against (`docs/design-decisions.md`, row 8): the release build
//! of `crates/ui/workspace/examples/empty_window.rs`. It runs cloaked under `--test-driver`, as the
//! app under test does, so both windows are measured the same way.
//!
//! Doesn't own: the measurement (`idle.rs`) or the app (`driver/`).

use std::{
    env,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
};

use anyhow::{Context, Result, ensure};

use crate::rendered::window::AppWindow;

const EXAMPLE_FILE: &str = "empty_window.exe";

/// The release build of the baseline example, in the target folder the release app is built to.
/// The test binary sits at `<target>/debug/deps/`, so the target folder is its fourth ancestor,
/// whichever folder `CARGO_TARGET_DIR` names.
pub fn binary() -> Result<PathBuf> {
    let target = env::current_exe()?
        .ancestors()
        .nth(3)
        .context("the test binary is not inside a target folder")?
        .to_path_buf();
    let path = target.join("release").join("examples").join(EXAMPLE_FILE);
    ensure!(
        path.is_file(),
        "the empty-window baseline is not built at {}: run `cargo build --release -p orin-ui-workspace --example empty_window` first",
        path.display()
    );
    Ok(path)
}

/// The baseline window while it is measured. Dropping it stops the process, so a failed run leaves
/// nothing running.
pub struct EmptyWindow {
    child: Child,
}

impl EmptyWindow {
    /// Starts the baseline cloaked, and waits until its window exists.
    pub fn start(binary: &Path) -> Result<Self> {
        let child = Command::new(binary)
            .arg("--test-driver")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .spawn()
            .with_context(|| format!("start the empty-window baseline {}", binary.display()))?;
        let window = Self { child };
        AppWindow::wait(window.pid())?;
        Ok(window)
    }

    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    /// Errors once the baseline has exited, so a measurement of it can't read as idle.
    pub fn ensure_running(&mut self) -> Result<()> {
        ensure!(
            self.child.try_wait()?.is_none(),
            "the empty-window baseline exited during the measurement"
        );
        Ok(())
    }
}

impl Drop for EmptyWindow {
    fn drop(&mut self) {
        match self.child.try_wait() {
            Ok(None) => stop(&mut self.child),
            Ok(Some(_)) => {}
            Err(error) => tracing::warn!(%error, "the empty-window baseline's state is unknown"),
        }
    }
}

/// Kills a running baseline and reaps it, logging (not hiding) either failure.
fn stop(child: &mut Child) {
    if let Err(error) = child.kill() {
        tracing::warn!(%error, "the empty-window baseline could not be stopped");
    }
    if let Err(error) = child.wait() {
        tracing::warn!(%error, "the empty-window baseline was not reaped");
    }
}
