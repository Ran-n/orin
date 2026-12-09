/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:21.278626
+ Revised: 	2026/12/02 16:35:21.278626
*/

//! Resolve with agent: while Git reports files in conflict, Source Control and Changes offer a
//! button, and a conflicted file's right-click menu an entry, that asks the selected agent (or a
//! new session of the agent chosen last) to resolve them. The conflicts are read from the Git
//! status as it is when clicked.
//!
//! Doesn't own: the message or its sending (`orin-ui-agents` `agent_list/conflicts.rs`).

use crate::{shared::SharedAccess, workspace::Workspace};
use gpui::{App, Context, Window};
use orin_project::FileStatus;
use std::path::{Path, PathBuf};

/// Said when the conflicts were resolved before the click.
pub const NO_CONFLICTS_LEFT: &str = "No merge conflicts are left";

impl Workspace {
    /// The project's files in conflict, in path order.
    pub(crate) fn conflicted_files(&self, cx: &App) -> Vec<PathBuf> {
        let model = self.project_model.read(cx);
        let Some(git) = model.git.as_ref() else {
            return Vec::new();
        };
        let mut paths: Vec<PathBuf> = git
            .files
            .iter()
            .filter(|(_, status)| **status == FileStatus::Conflict)
            .map(|(path, _)| path.clone())
            .collect();
        paths.sort();
        paths
    }

    /// Whether `path` is in conflict now.
    pub(crate) fn is_conflicted(&self, path: &Path, cx: &App) -> bool {
        let model = self.project_model.read(cx);
        model
            .git
            .as_ref()
            .and_then(|git| git.files.get(path))
            .is_some_and(|status| *status == FileStatus::Conflict)
    }

    /// Ask an agent to resolve the conflicts (`only` that file's, else all), showing its
    /// conversation.
    pub(crate) fn resolve_with_agent(
        &mut self,
        only: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.resolve_conflicts(only, cx) {
            self.leave_page(window, cx);
            self.reveal_conversation(window, cx);
        }
    }

    /// Send the conflicts to the selected agent, or to a new session of the agent chosen last;
    /// `false`, saying why, when none is left.
    pub(crate) fn resolve_conflicts(
        &mut self,
        only: Option<PathBuf>,
        cx: &mut Context<Self>,
    ) -> bool {
        let paths: Vec<PathBuf> = match only {
            Some(path) => vec![path]
                .into_iter()
                .filter(|path| self.is_conflicted(path, cx))
                .collect(),
            None => self.conflicted_files(cx),
        };
        if paths.is_empty() {
            self.fail(NO_CONFLICTS_LEFT, cx);
            return false;
        }
        let shown: Vec<&Path> = paths.iter().map(PathBuf::as_path).collect();
        let message = crate::agent_list::conflicts::conflicts_message(&shown);
        tracing::info!(target: "orin::agents", files = paths.len(), "merge conflicts sent to an agent");
        self.agent_list
            .update(cx, |list, cx| list.send_to_agent(message, cx));
        cx.notify();
        true
    }
}
