// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 12:23:29.030052
//+ Revised: 	2026/11/26 23:09:58.386589
// -----------------------------------------------------------------------------

//! The open project folder as a model every view observes: its tree as far as it has been read,
//! its Git status, the watcher that notices changes on disk, and the generation that tells
//! answers for this folder from answers for one opened before it.
//!
//! It draws nothing. The Files and Code views and the window shell read it; the shell opens
//! and closes folders, and tells the model when they have arrived.

mod folder_state;
mod in_flight;
mod reading;
#[cfg(all(test, feature = "test-support"))]
mod tests;
mod watching;

pub use crate::project_errors::EXTERNAL_CHANGE;
pub use folder_state::FolderState;

use crate::{events::EventSender, shared::Shared, shared::SharedAccess};
use folder_state::Unreadable;
use gpui::{Context, Entity, EventEmitter};
use in_flight::InFlight;
use orin_project::{Entry, GitStatus, Project, ProjectWatch};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};
use watching::Pending;

/// What the model tells the views that show it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectEvent {
    /// Files changed on disk and the tree was read again; the open file may have changed too.
    ChangedOnDisk,
}

/// Whether a file is being written: a save in flight would read back as an outside change.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Saving {
    InFlight,
    #[default]
    Idle,
}

/// What Git last answered for the open folder.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GitAnswer {
    /// Nothing yet: the first status is still being read.
    #[default]
    Awaited,
    /// Its status, or that the folder is no repository.
    Arrived,
    /// It couldn't be read (shown in the status bar).
    Failed,
    /// It wasn't asked: no worker took the read. A refresh asks again.
    Refused,
}

pub struct ProjectModel {
    shared: Entity<Shared>,
    sender: EventSender,
    pub project: Option<Project>,
    /// Each read folder's entries, by its path inside the project ("" is the root).
    pub entries: BTreeMap<PathBuf, Vec<Entry>>,
    /// Branch and changed files for the Files column's decorations and the status bar.
    pub git: Option<GitStatus>,
    /// Whether that is known yet.
    pub git_answer: GitAnswer,
    pub watch: Option<ProjectWatch>,
    /// The changes the watcher noticed that are not yet read.
    watch_pending: Option<Pending>,
    /// What is being read now.
    in_flight: InFlight,
    /// The last listing of the root worked. While it doesn't (an unplugged drive), folders that
    /// can't be found are kept open for when it comes back.
    root_listed: bool,
    /// Why each folder whose last listing failed could not be read.
    unreadable: BTreeMap<PathBuf, Unreadable>,
    /// A folder is being opened or closed.
    pub loading: bool,
    /// Raised whenever the folder changes, so answers for the one before are ignored.
    pub generation: u64,
}

impl EventEmitter<ProjectEvent> for ProjectModel {}

impl SharedAccess for ProjectModel {
    fn shared(&self) -> &Entity<Shared> {
        &self.shared
    }
}

impl ProjectModel {
    pub fn new(shared: Entity<Shared>, sender: EventSender) -> Self {
        Self {
            shared,
            sender,
            project: None,
            entries: BTreeMap::new(),
            git: None,
            git_answer: GitAnswer::Awaited,
            watch: None,
            watch_pending: None,
            in_flight: InFlight::default(),
            root_listed: true,
            unreadable: BTreeMap::new(),
            loading: false,
            generation: 0,
        }
    }

    pub fn root(&self) -> Option<&Path> {
        self.project.as_ref().map(Project::root)
    }

    pub fn is_current(&self, generation: u64) -> bool {
        generation == self.generation
    }

    /// Start a new generation: answers still on their way belong to the folder before.
    pub fn advance(&mut self) -> u64 {
        self.generation += 1;
        self.in_flight = InFlight::default();
        self.generation
    }

    /// `project` arrived with its root listing: show it, and read what was open in it.
    pub fn open(&mut self, project: Project, entries: Vec<Entry>, cx: &mut Context<Self>) {
        self.project = Some(project);
        self.entries.clear();
        self.entries.insert(PathBuf::new(), entries);
        self.git = None;
        self.git_answer = GitAnswer::Awaited;
        self.root_listed = true;
        self.unreadable_forgotten(cx);
        self.load_git_status(cx);
        let open = self.visible_folders(cx);
        self.load_folders(open, cx);
        cx.notify();
    }

    /// No folder any more; returns the watcher, to be dropped off the UI thread.
    pub fn forget(&mut self, cx: &mut Context<Self>) -> Option<ProjectWatch> {
        self.advance();
        self.project = None;
        self.entries.clear();
        self.git = None;
        self.git_answer = GitAnswer::Awaited;
        self.watch_pending = None;
        self.unreadable_forgotten(cx);
        cx.notify();
        self.watch.take()
    }
}
