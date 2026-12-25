/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 13:47:19.974721
+ Revised: 	2026/12/24 15:52:01.880466
*/

//! Starting the app again with the settings an earlier run saved.

use super::AppDriver;
use crate::rendered::{fixture::LaunchOptions, privacy};
use anyhow::Result;
use serde_json::{Value, json};
use std::fs;

impl AppDriver {
    /// Start again on the project with `saved` as the settings file, as the next run would.
    pub fn restart_with(saved: &Value) -> Result<Self> {
        let scratch = privacy::scratch()?;
        // The project is made anew in another folder: it opens as one Orin hasn't seen, with no file
        // open, and the old one isn't open beside it.
        let mut saved = saved.clone();
        saved["project"] = Value::Null;
        saved["open_projects"] = json!([]);
        fs::write(
            scratch.path().join("settings.json"),
            serde_json::to_string(&saved)?,
        )?;
        let options = LaunchOptions {
            open_project: true,
            ..LaunchOptions::default()
        };
        Self::start_isolated(options, scratch)
    }

    /// Quit and start again in the same folder, with the project and settings as they were left.
    pub fn restart(self) -> Result<Self> {
        self.restart_as(LaunchOptions {
            open_project: true,
            ..LaunchOptions::default()
        })
    }

    /// Quit and start again in the same folder with `options`, such as the account service a test
    /// named the first time.
    pub fn restart_as(self, options: LaunchOptions) -> Result<Self> {
        self.restart_after(options, |_| Ok(()))
    }

    /// Quit, let `prepare` change what Orin left in its folder, then start again there.
    pub fn restart_after(
        mut self,
        options: LaunchOptions,
        prepare: impl FnOnce(&std::path::Path) -> Result<()>,
    ) -> Result<Self> {
        self.shutdown()?;
        let scratch = std::mem::replace(&mut self.scratch, privacy::scratch()?);
        prepare(scratch.path())?;
        Self::start_isolated(options, scratch)
    }
}
