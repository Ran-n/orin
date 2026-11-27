// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 13:47:19.974721
//+ Revised: 	2026/11/24 11:25:43.398752
// -----------------------------------------------------------------------------

//! Starting the app again with the settings an earlier run saved.

use super::AppDriver;
use crate::rendered::{fixture::LaunchOptions, privacy};
use anyhow::Result;
use serde_json::Value;
use std::fs;

impl AppDriver {
    /// Start again on the project with `saved` as the settings file, as the next run would.
    pub fn restart_with(saved: &Value) -> Result<Self> {
        let scratch = privacy::scratch()?;
        fs::write(
            scratch.path().join("settings.json"),
            serde_json::to_string(saved)?,
        )?;
        let options = LaunchOptions {
            open_project: true,
            ..LaunchOptions::default()
        };
        Self::start_isolated(options, scratch)
    }

    /// Quit and start again in the same folder, with the project and settings as they were left.
    pub fn restart(mut self) -> Result<Self> {
        self.shutdown()?;
        let scratch = std::mem::replace(&mut self.scratch, privacy::scratch()?);
        let options = LaunchOptions {
            open_project: true,
            ..LaunchOptions::default()
        };
        Self::start_isolated(options, scratch)
    }
}
