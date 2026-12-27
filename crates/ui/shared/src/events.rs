/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 17:26:59.738569
+ Revised: 	2026/12/27 05:07:06.640402
*/

//! Messages crossing from bounded IO workers to the GPUI thread.

use orin_agents::{AgentSession, Provider, ProviderStatus, accounts::Account};
use orin_project::{Entry, FileContent, Project, ProjectError};
use orin_terminal::Session;
use std::{path::PathBuf, sync::mpsc};

/// What a decision on an agent's changed file came to: the file staged, or the agent's edits
/// undone.
#[derive(Debug)]
pub enum Decided {
    Staged(Result<(), ProjectError>),
    Undone(Result<orin_project::Reversed, orin_project::RevertError>),
}

/// An opened project, its root listing, and its file watcher (which may fail independently).
pub type ProjectLoad = (
    Project,
    Vec<Entry>,
    Result<orin_project::ProjectWatch, ProjectError>,
);

pub enum Event {
    ProjectClosed {
        generation: u64,
        result: std::io::Result<()>,
    },
    Project {
        generation: u64,
        result: Result<ProjectLoad, ProjectError>,
    },
    Directory {
        generation: u64,
        path: PathBuf,
        result: Result<Vec<Entry>, ProjectError>,
    },
    /// The open file, read for editor group `group`.
    File {
        generation: u64,
        group: usize,
        result: Result<FileContent, ProjectError>,
    },
    Diff {
        generation: u64,
        group: usize,
        result: Result<String, ProjectError>,
    },
    Providers {
        path: Option<std::ffi::OsString>,
        providers: Vec<(Provider, ProviderStatus)>,
    },
    Accounts {
        path: Option<std::ffi::OsString>,
        accounts: Vec<Account>,
    },
    /// An agent started, or why not, for the place it was started in.
    Agent {
        place: crate::shell_data::Workplace,
        provider: Provider,
        result: anyhow::Result<AgentSession>,
    },
    Shell {
        generation: u64,
        result: anyhow::Result<Session>,
    },
    /// The open project's session history was read, for the project opened as `generation`.
    History {
        generation: u64,
        result: anyhow::Result<orin_agents::history::History>,
    },
    /// Writing the session history failed: the reason, to show.
    HistorySaved(Result<(), String>),
    /// A look at an engine's models ended: the models it lists, or why they couldn't be read.
    Models {
        provider: Provider,
        result: anyhow::Result<orin_agents::ConfigOption>,
    },
    FileSaved {
        generation: u64,
        group: usize,
        result: Result<FileContent, ProjectError>,
    },
    FileObserved {
        generation: u64,
        group: usize,
        result: Result<FileContent, ProjectError>,
    },
    /// The selected agent's changed files, counted against the last commit.
    ChangeStats {
        generation: u64,
        result: Result<Vec<orin_project::ChangedFile>, ProjectError>,
    },
    /// The chosen changed file's diff (outside Git, the file itself).
    ChangeDiff {
        generation: u64,
        result: Result<String, ProjectError>,
    },
    /// What accepting or undoing an agent's change to a file came to.
    ChangeDecided {
        generation: u64,
        outcome: Decided,
    },
    /// The project's branch and changed files; `None` outside a Git repository.
    Git {
        generation: u64,
        /// Boxed: a status with many changed files is far larger than the other events.
        result: Box<Result<Option<orin_project::GitStatus>, ProjectError>>,
    },
    /// A finished update check; `manual` when the user pressed Check now.
    UpdateChecked {
        manual: bool,
        status: orin_update::check::UpdateStatus,
        at: u64,
    },
    /// Bytes of the update downloaded so far, and its declared size.
    UpdateProgress {
        read: u64,
        total: Option<u64>,
    },
    /// The update was verified and installed (its version and the file to start), or why not.
    UpdateInstalled(Result<(semver::Version, PathBuf), orin_update::release::UpdateError>),
    /// The newest recovery copy the user hasn't been told about, if there is one.
    RecoveryChecked(Option<PathBuf>),
    Stopped(Result<(), String>),
    Saved(Result<(), SettingsRefused>),
    /// An Orin account request finished: the generation it was started with, and what came of it.
    OrinAccount {
        generation: u64,
        outcome: orin_account::Outcome,
    },
    /// A profile request finished (the picture or the display name): the profile's generation when
    /// it was sent, and what came of it.
    OrinProfile {
        generation: u64,
        outcome: orin_account::ProfileOutcome,
    },
    /// A preferences request finished: the sync's generation when it was sent, and its answer.
    OrinSync {
        generation: u64,
        answer: orin_account::SyncAnswer,
    },
    /// The settings file read again by Retry saving, after it couldn't be read at start.
    /// Boxed: the settings are far larger than the other events.
    SettingsReread(Box<Result<orin_settings::WorkspaceSettings, SettingsRefused>>),
}

/// Why the settings file couldn't be read or written.
#[derive(Debug)]
pub struct SettingsRefused {
    /// For the person, in the language in use.
    pub said: String,
    /// A newer Orin wrote the file, so only an update can read it.
    pub from_newer: bool,
}

/// The sending end of the window's event queue. Each send also wakes the window, which sleeps
/// until there is news (`orin_process::wake`).
#[derive(Clone)]
pub struct EventSender(mpsc::Sender<Event>);

impl EventSender {
    /// Queue `event` for the window and wake it; an error means the window is gone.
    pub fn send(&self, event: Event) -> Result<(), WindowClosed> {
        let sent = self.0.send(event).map_err(|_| WindowClosed);
        orin_process::wake::signal();
        sent
    }
}

/// The window closed before a worker's news reached it; the news is dropped with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowClosed;

impl std::fmt::Display for WindowClosed {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("the window closed")
    }
}

impl std::error::Error for WindowClosed {}

/// A new event queue: the sender for the workers, the receiver for the window.
pub fn channel() -> (EventSender, mpsc::Receiver<Event>) {
    let (sender, receiver) = mpsc::channel();
    (EventSender(sender), receiver)
}
