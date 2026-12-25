/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 15:13:22.631944
+ Revised: 	2026/12/24 20:23:01.498743
*/

//! One running Orin under test: starting it, sending it commands, reading its state and quitting it.
//! Mouse and keyboard messages are posted by `window.rs`; the replies are read by `protocol.rs`.

use std::{
    path::{Path, PathBuf},
    process::Child,
    rc::Rc,
    thread,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use tempfile::TempDir;

use super::privacy;
use super::window::AppWindow;

mod actions;
mod leftovers;
mod pipe;
mod restart;
mod scroll;
mod start;

/// For the budgets that wait otherwise than the default: the streaming one longer, opening a file
/// with a finer poll.
pub use actions::Wait;
#[cfg(feature = "agent-fixture")]
pub(crate) use actions::center_of;
use leftovers::Leftovers;
pub use leftovers::processes;
#[cfg(feature = "agent-fixture")]
pub use leftovers::{Started, ensure_ended, started_by};
pub use pipe::Pipe;

pub struct AppDriver {
    child: Child,
    pipe: Rc<Pipe>,
    /// What a copy of Orin may have started. Before the scratch folder, as fields are dropped in
    /// order, and after the app itself, which is closed first and may start one as it quits.
    _leftovers: Option<Leftovers>,
    scratch: TempDir,
    pub window: AppWindow,
}

impl AppDriver {
    pub fn fixture_file(&self, relative: &str) -> PathBuf {
        self.scratch.path().join("fixture").join(relative)
    }

    /// The pipe, for another of its windows.
    #[cfg(feature = "agent-fixture")]
    pub(super) fn pipe(&self) -> Rc<Pipe> {
        self.pipe.clone()
    }

    pub fn child_id(&self) -> u32 {
        self.child.id()
    }

    pub fn scratch(&self) -> &Path {
        self.scratch.path()
    }

    /// Wait for the app to exit on its own (after an update restart, for example).
    pub fn wait_exit(&mut self, within: Duration) -> Result<std::process::ExitStatus> {
        let deadline = Instant::now() + within;
        loop {
            if let Some(status) = self.child.try_wait()? {
                return Ok(status);
            }
            if Instant::now() >= deadline {
                bail!("native app did not exit: {}", self.logs());
            }
            thread::sleep(Duration::from_millis(50));
        }
    }

    /// Errors once the app has exited. A measurement taken after that would read frozen CPU times
    /// as idle, so the budget tests check this after they sample.
    #[cfg(windows)]
    pub fn ensure_running(&mut self) -> Result<()> {
        if let Some(status) = self.child.try_wait()? {
            bail!(
                "native app exited with {status} during the measurement: {}",
                self.logs()
            );
        }
        Ok(())
    }

    pub fn request(&mut self, command: Value) -> Result<Value> {
        self.pipe.request(command).with_context(|| self.logs())
    }

    /// What the app shows. Refused when it names whoever runs the tests, so no capture of it
    /// can end up in a baseline or the README.
    pub fn state(&mut self) -> Result<Value> {
        self.window.wake()?;
        let state = self.request(json!({"command": "state"}))?["state"].take();
        if !self.window.live.get() {
            privacy::assert_nothing_personal(&state)?;
        }
        Ok(state)
    }

    /// For a live session on the tester's own agent account, whose replies can name them (Claude
    /// Code's `/compact` summary names its transcript in their home folder): the state is no
    /// longer checked for their name, and the window refuses every capture instead.
    #[cfg(feature = "agent-fixture")]
    pub fn go_live(&mut self) {
        self.window.live.set(true);
    }

    pub fn resize(&mut self, width: u32, height: u32) -> Result<()> {
        self.request(json!({"command": "resize", "width": width, "height": height}))?;
        // Until then its controls are said to be where they were.
        self.wait_for("the window's new width", |state| {
            state["window_width"].as_f64() == Some(f64::from(width))
        })?;
        thread::sleep(Duration::from_millis(300));
        Ok(())
    }

    /// Quit. Orin has 10 s to log that it is done; the system then has longer to end the process,
    /// which on a busy disk outlives Orin's own code by many seconds.
    pub fn shutdown(&mut self) -> Result<()> {
        self.request(json!({"command": "quit"}))?;
        let asked = Instant::now();
        let mut deadline = asked + Duration::from_secs(10);
        loop {
            if let Some(status) = self.child.try_wait()? {
                ensure!(
                    status.success(),
                    "native app exited with {status}: {}",
                    self.logs()
                );
                return Ok(());
            }
            if Instant::now() >= deadline {
                let longest = asked + Duration::from_secs(60);
                if deadline == longest || !self.logs().contains("Orin exited") {
                    bail!("native app did not shut down cleanly: {}", self.logs());
                }
                deadline = longest;
            }
            thread::sleep(Duration::from_millis(50));
        }
    }
}

impl Drop for AppDriver {
    fn drop(&mut self) {
        if self.child.try_wait().ok().flatten().is_some() {
            return;
        }
        let quit = self.pipe.send(&mut json!({"command": "quit"}));
        noted("asking Orin to quit", quit);
        // A quit already ends its window's input elsewhere.
        #[cfg(windows)]
        self.window.close();
        let deadline = Instant::now() + Duration::from_secs(5);
        while self.child.try_wait().ok().flatten().is_none() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(50));
        }
        if self.child.try_wait().ok().flatten().is_none() {
            noted("stopping Orin", self.child.kill());
        }
        noted("waiting for Orin to end", self.child.wait());
    }
}

/// Say what a step of the teardown couldn't do: a test that ends can't fail on it any more, and
/// an Orin left running would otherwise go unmentioned.
pub(crate) fn noted<T, E: std::fmt::Display>(what: &str, result: Result<T, E>) {
    if let Err(error) = result {
        crate::rendered::note::note(&format!("{what} failed: {error}"));
    }
}
