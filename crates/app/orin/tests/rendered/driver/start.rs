/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 17:01:50.741154
+ Revised: 	2026/12/24 13:44:43.819726
*/

//! Launching the app under test: the constructors of [`AppDriver`] that start Orin in a scratch
//! folder, with or without a project, an agent or remembered folders, and wait until it has drawn
//! its workspace. Driving a running app is in the parent module.

#[cfg(feature = "agent-fixture")]
use std::path::PathBuf;
use std::{fs, rc::Rc};

use anyhow::Result;
use serde_json::json;
use tempfile::TempDir;

use super::{AppDriver, Pipe, leftovers::Leftovers};
use crate::rendered::{
    fixture::{self, LaunchOptions},
    privacy,
    window::AppWindow,
};

impl AppDriver {
    /// With the fixture project open.
    pub fn start() -> Result<Self> {
        Self::start_with(LaunchOptions {
            open_project: true,
            ..LaunchOptions::default()
        })
    }

    /// No project, with two remembered folders: the fixture project and one since deleted.
    pub fn start_with_recent_projects() -> Result<Self> {
        let scratch = privacy::scratch()?;
        let recent = [scratch.path().join("fixture"), scratch.path().join("gone")];
        fs::write(
            scratch.path().join("settings.json"),
            serde_json::to_string(&json!({"schema_version": 2, "recent_projects": recent}))?,
        )?;
        Self::start_isolated(LaunchOptions::default(), scratch)
    }

    #[cfg(feature = "agent-fixture")]
    pub fn start_with_agent() -> Result<Self> {
        Self::start_with(LaunchOptions {
            open_project: true,
            agent_program: Some(PathBuf::from(env!("CARGO_BIN_EXE_orin-test-agent"))),
            ..LaunchOptions::default()
        })
    }

    pub fn start_with(options: LaunchOptions) -> Result<Self> {
        Self::start_isolated(options, privacy::scratch()?)
    }

    /// Start in a scratch folder the caller prepared (for example with a copy of Orin in it).
    pub fn start_in(scratch: TempDir, options: LaunchOptions) -> Result<Self> {
        Self::start_isolated(options, scratch)
    }

    pub(super) fn start_isolated(options: LaunchOptions, scratch: TempDir) -> Result<Self> {
        let leftovers = options.executable.as_deref().and_then(Leftovers::of);
        let mut child = fixture::launch(scratch.path(), &options)?;
        let pipe = Rc::new(Pipe::of(&mut child)?);
        let window = match AppWindow::wait(child.id()) {
            Ok(window) => window.driven_by(pipe.clone(), None),
            Err(error) => {
                super::noted("stopping Orin", child.kill());
                super::noted("waiting for Orin to end", child.wait());
                return Err(error);
            }
        };
        let mut driver = Self {
            child,
            pipe,
            _leftovers: leftovers,
            scratch,
            window,
        };
        driver.wait_for("rendered workspace", |state| {
            state["controls"]
                .as_array()
                .is_some_and(|controls| !controls.is_empty())
        })?;
        Ok(driver)
    }
}
