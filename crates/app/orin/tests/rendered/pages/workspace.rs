/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 20:07:33.976351
+ Revised: 	2026/12/02 18:46:13.466829
*/

//! The workspace of an open project, once its shell and Git status have loaded.

use anyhow::Result;
use serde_json::Value;
use std::time::Duration;

use crate::rendered::{
    driver::{AppDriver, Wait},
    state::has_control,
};

/// How long the shell and the first Git read may take: both start a process of their own, which
/// on a machine whose every core is busy has taken more than the usual 10 s. The wait ends as soon
/// as both are there.
const LOADED_WITHIN: Duration = Duration::from_secs(30);

pub struct Workspace<'a> {
    pub(super) app: &'a mut AppDriver,
}

impl Workspace<'_> {
    /// Wait for the shell and the Git status, which load on their own threads in either order:
    /// the shell has printed its prompt, the branch is known, and the Files rows carry their badges.
    pub fn wait_loaded(&mut self) -> Result<Value> {
        let wait = Wait {
            within: LOADED_WITHIN,
            ..Wait::default()
        };
        self.app
            .wait_for_with("autostarted shell and Git status", wait, loaded)
    }
}

/// Whether the shell has printed its prompt and the Git status reached the Files rows.
pub fn loaded(state: &Value) -> bool {
    state["terminal"]["running"] == true
        && state["terminal"]["output"]
            .as_str()
            .is_some_and(|output| output.contains('>'))
        && state["git"]["branch"].is_string()
        && has_control(state, "git-README.md")
}

#[cfg(test)]
mod tests {
    use super::loaded;
    use serde_json::json;

    #[test]
    fn the_workspace_is_loaded_once_shell_and_git_are() {
        let state = json!({
            "terminal": {"running": true, "output": ">"},
            "git": {"branch": "main"},
            "controls": [{"id": "git-README.md"}],
        });
        assert!(loaded(&state));
    }

    #[test]
    fn a_shell_without_its_prompt_is_still_loading() {
        let state = json!({
            "terminal": {"running": true, "output": ""},
            "git": {"branch": "main"},
            "controls": [{"id": "git-README.md"}],
        });
        assert!(!loaded(&state));
    }
}
