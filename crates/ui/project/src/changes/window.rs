/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 01:24:47.569110
+ Revised: 	2026/12/02 16:35:29.988768
*/

//! What the Changes tab and the window tell each other: the selected agent, and what the tab asks
//! the window to do.

use super::ChangedFile;
use gpui::EntityId;
use std::path::PathBuf;

/// The selected agent as the window tells it: its session, the files it reported changing, and
/// what can be decided on each. Paths are as the agent reported them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectedAgent {
    pub session: EntityId,
    pub changed_files: Vec<PathBuf>,
    /// The files whose change the developer accepted.
    pub reviewed: Vec<PathBuf>,
    /// The files the agent reported its edits to, which Reject can undo.
    pub revertible: Vec<PathBuf>,
    /// The files the agent's newest tool call touches while it works.
    pub working: Vec<PathBuf>,
}

/// One of the selected agent's changed files, with the session it belongs to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentFile {
    pub session: EntityId,
    pub file: ChangedFile,
}

/// What the Changes tab asks of the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChangesEvent {
    /// Open the file as an editable tab.
    Open(PathBuf),
    /// Resolve with agent: ask an agent to resolve the project's merge conflicts.
    ResolveConflicts,
    /// The agent's change to `reported` was accepted.
    Accepted {
        session: EntityId,
        reported: PathBuf,
    },
    /// Undo the agent's edits to the file: the window answers with `ChangesView::undo` or
    /// `ChangesView::refuse`.
    Undo(AgentFile),
    /// The agent's edits to `path` (in the project) were undone.
    Undone {
        session: EntityId,
        path: PathBuf,
        /// The file as the agent reported it.
        reported: PathBuf,
    },
}
