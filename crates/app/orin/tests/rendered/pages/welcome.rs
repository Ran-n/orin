// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 20:07:32.690855
//+ Revised: 	2026/11/18 20:07:32.690855
// -----------------------------------------------------------------------------

//! The Welcome page shown without a project: its first steps and the Recent folders.

use anyhow::Result;
use serde_json::Value;

use crate::rendered::{
    driver::AppDriver,
    state::{control_enabled, has_control},
};

pub struct Welcome<'a> {
    pub(super) app: &'a mut AppDriver,
}

impl Welcome<'_> {
    /// Wait for the page with both remembered folders listed.
    pub fn wait_with_recent_folders(&mut self) -> Result<Value> {
        self.app.wait_for("welcome page", |state| {
            state["page"] == "welcome" && has_control(state, "recent-1")
        })
    }

    /// Wait for the page after a project closed, its Recent list usable again.
    pub fn wait_after_closing(&mut self) -> Result<Value> {
        self.app.wait_for("welcome again", |state| {
            state["page"] == "welcome"
                && state["project_root"].is_null()
                && control_enabled(state, "recent-0") == Some(true)
        })
    }

    /// The × of Recent row `index`, waiting for the list to be one shorter.
    pub fn forget(&mut self, index: usize) -> Result<Value> {
        let listed = recent_count(&self.app.state()?);
        self.app.click(&format!("recent-remove-{index}"))?;
        self.app.wait_for("forgotten folder", |state| {
            recent_count(state) + 1 == listed
        })
    }

    /// Click Recent row `index`, waiting for its project to open.
    pub fn open_recent(&mut self, index: usize) -> Result<Value> {
        self.app.click(&format!("recent-{index}"))?;
        self.app.wait_for("project opened from Recent", |state| {
            !state["project_root"].is_null() && state["page"].is_null()
        })
    }
}

/// How many folders the Recent list holds.
pub fn recent_count(state: &Value) -> usize {
    state["recent_projects"].as_array().map_or(0, Vec::len)
}

#[cfg(test)]
mod tests {
    use super::recent_count;

    #[test]
    fn the_recent_list_counts_its_folders() {
        let state = serde_json::json!({"recent_projects": ["a", "b"]});
        assert_eq!(recent_count(&state), 2);
    }

    #[test]
    fn no_recent_list_counts_as_empty() {
        assert_eq!(recent_count(&serde_json::json!({})), 0);
    }
}
