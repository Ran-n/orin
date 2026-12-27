/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 14:53:55.229400
+ Revised: 	2026/12/27 04:09:28.166090
*/

//! The review region's Changes tab: the selected agent's changed files, each with its Git letter
//! and line counts against the last commit, and the chosen one's diff below them.
//!
//! The list follows the selected agent. Counts and diffs are read off the UI thread and read
//! again when the agent reports another file or something changes on disk.

mod decision;
#[cfg(test)]
mod decision_tests;
mod diff_pane;
#[cfg(all(test, feature = "test-support"))]
mod diff_tests;
mod diff_words;
mod fetch;
mod keyboard;
#[cfg(test)]
mod keyboard_tests;
#[cfg(test)]
mod press_tests;
#[cfg(test)]
mod refused_tests;
mod render;
mod resolve;
#[cfg(test)]
mod resolve_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_outcomes;
mod window;

use super::{
    controls::Controls,
    diff_view::DiffList,
    events::EventSender,
    project_model::{GitAnswer, ProjectEvent, ProjectModel},
    sentence::Sentence,
    shared::{Shared, SharedAccess},
};
use gpui::{App, Context, Entity, EntityId, EventEmitter, FocusHandle, ScrollHandle};
use std::{collections::HashMap, path::PathBuf};

use diff_words::DiffWords;
use orin_i18n::Language;
pub use orin_project::ChangedFile;

/// Whether the project is in Git, which decides what a changed file is compared with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tracking {
    /// In Git: counts and diffs against the last commit.
    Git,
    /// Not in Git: no counts, and the file as it is now.
    Untracked,
}

/// Whether the listed files have been counted, which an empty list alone doesn't say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Counting {
    Awaited,
    Done,
}

/// What the list is showing: whose files, which ones, and whether the project is in Git.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Listing {
    session: EntityId,
    reported: Vec<PathBuf>,
    /// Git's answer decides how files are compared; `Err` while it is awaited or was unreadable.
    tracking: Result<Tracking, GitAnswer>,
}

pub use decision::{refused_text, unsaved_text};
pub use window::{AgentFile, ChangesEvent, SelectedAgent};

pub struct ChangesView {
    shared: Entity<Shared>,
    controls: Controls,
    sender: EventSender,
    project: Entity<ProjectModel>,
    /// The selected agent, set by the window whenever the agents change.
    agent: Option<SelectedAgent>,
    listing: Option<Listing>,
    pub files: Vec<ChangedFile>,
    counting: Counting,
    /// A count couldn't be started: it is asked again when the project is next read.
    recount: bool,
    /// The last count failed and was asked again, once: Git may only have been slow.
    count_asked_again: bool,
    /// Why the files couldn't be counted, or the diff read; shown in place of the diff.
    pub error: Option<Sentence>,
    /// Each session's chosen file, for as long as its folder is open.
    chosen: HashMap<EntityId, PathBuf>,
    /// The folder `chosen` is of (`ProjectModel::generation`).
    folder: u64,
    /// How far the file list is scrolled.
    list_scroll: ScrollHandle,
    focus: FocusHandle,
    /// The file the arrow keys are on, marked while the list has the keyboard.
    cursor: Option<PathBuf>,
    /// The diff, a tab stop whose keys scroll it.
    diff_focus: FocusHandle,
    pub diff: DiffList,
    /// The diff's text, kept for the test driver.
    pub diff_text: String,
    /// Orin's own words at the start of `diff_text`, and the language they were said in.
    diff_words: (DiffWords, Language),
    /// The file `diff_text` is of.
    diff_of: Option<PathBuf>,
    /// The file whose diff failed and is asked again, once: Git may only have been slow.
    diff_asked_again: Option<PathBuf>,
    pub stats_generation: u64,
    pub diff_generation: u64,
    /// The chosen file's Accept or Reject, and the one under way.
    decision: decision::Decision,
    pending: Option<window::AgentFile>,
    pub decision_generation: u64,
}

impl EventEmitter<ChangesEvent> for ChangesView {}

impl SharedAccess for ChangesView {
    fn shared(&self) -> &Entity<Shared> {
        &self.shared
    }
}

impl ChangesView {
    pub fn new(
        parts: (Entity<Shared>, Controls, EventSender),
        project: Entity<ProjectModel>,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::listen_to(&project, cx);
        let (shared, controls, sender) = parts;
        let folder = project.read(cx).generation;
        Self {
            shared,
            controls,
            sender,
            project,
            agent: None,
            listing: None,
            files: Vec::new(),
            counting: Counting::Awaited,
            recount: false,
            error: None,
            chosen: HashMap::new(),
            folder,
            list_scroll: ScrollHandle::new(),
            focus: cx.focus_handle().tab_stop(true),
            cursor: None,
            diff_focus: cx.focus_handle().tab_stop(true),
            diff: DiffList::default(),
            diff_text: String::new(),
            diff_words: Default::default(),
            diff_of: None,
            diff_asked_again: None,
            count_asked_again: false,
            stats_generation: 0,
            diff_generation: 0,
            decision: decision::Decision::default(),
            pending: None,
            decision_generation: 0,
        }
    }

    /// Follow the project's folder, and read again what changes on disk.
    fn listen_to(project: &Entity<ProjectModel>, cx: &mut Context<Self>) {
        cx.observe(project, |view, _, cx| {
            view.forget_closed_folder(cx);
            view.follow(cx);
        })
        .detach();
        cx.subscribe(project, |view, _, event, cx| {
            if *event == ProjectEvent::ChangedOnDisk {
                view.reread(cx);
            }
        })
        .detach();
    }

    /// Follow `agent`, the selected agent (none while no session is selected).
    pub fn set_agent(&mut self, agent: Option<SelectedAgent>, cx: &mut Context<Self>) {
        if agent != self.agent {
            self.agent = agent;
            self.follow(cx);
        }
    }

    /// The selected session and its reported files, if one is selected.
    fn current_listing(&self, cx: &App) -> Option<Listing> {
        let agent = self.agent.as_ref()?;
        Some(Listing {
            session: agent.session,
            reported: agent.changed_files.clone(),
            tracking: self.git_tracking(cx),
        })
    }

    /// How the project's files are compared, once Git has answered for it.
    fn git_tracking(&self, cx: &App) -> Result<Tracking, GitAnswer> {
        let project = self.project.read(cx);
        match project.git_answer {
            GitAnswer::Arrived if project.git.is_some() => Ok(Tracking::Git),
            GitAnswer::Arrived => Ok(Tracking::Untracked),
            answer => Err(answer),
        }
    }

    /// How many files the selected agent changed, for the tab's badge.
    /// Once counted, the files inside the project that the list shows; before, what the agent
    /// reported.
    pub fn count(&self, cx: &App) -> usize {
        match self.counting {
            Counting::Done if self.listing.is_some() => self.files.len(),
            _ => self.reported_count(cx),
        }
    }

    /// How many files the selected agent reported changing, inside the project or not.
    pub(super) fn reported_count(&self, cx: &App) -> usize {
        self.current_listing(cx)
            .map_or(0, |listing| listing.reported.len())
    }

    /// A closed session takes its chosen file with it: nothing keeps a choice for a session that is
    /// gone.
    pub fn forget_session(&mut self, session: EntityId) {
        self.chosen.remove(&session);
    }

    /// A closed folder takes its sessions with it, and what was chosen in them.
    fn forget_closed_folder(&mut self, cx: &App) {
        let folder = self.project.read(cx).generation;
        if folder != self.folder {
            self.folder = folder;
            self.chosen.clear();
        }
    }

    /// Read the list again when the selected agent, its files, or Git's presence changed, or the
    /// last count couldn't be started.
    fn follow(&mut self, cx: &mut Context<Self>) {
        let listing = self.current_listing(cx);
        if listing == self.listing && !self.recount {
            return;
        }
        let switched = listing.as_ref().map(|listing| listing.session)
            != self.listing.as_ref().map(|listing| listing.session);
        self.listing = listing;
        if switched {
            self.forget_files();
        }
        self.reread(cx);
    }

    /// Nothing of the agent before stays: not its files, their diff or errors, nor an answer still
    /// on its way.
    fn forget_files(&mut self) {
        self.files.clear();
        self.forget_decision();
        self.cursor = None;
        self.counting = Counting::Awaited;
        self.recount = false;
        self.error = None;
        self.stats_generation += 1;
        self.diff_generation += 1;
        self.show_diff(None, DiffWords::None, "");
        self.diff.reset_scroll();
    }

    /// The file whose diff is shown: this session's choice, or the first listed.
    pub fn chosen_file(&self) -> Option<&ChangedFile> {
        let session = self.listing.as_ref()?.session;
        let chosen = self.chosen.get(&session);
        chosen
            .and_then(|path| {
                self.files
                    .iter()
                    .find(|file| file.path == *path || file.reported == *path)
            })
            .or_else(|| self.files.first())
    }

    /// Show `path`'s diff (as listed, or as the agent reported it) and remember it as this
    /// session's choice; a file not counted yet is shown once it is.
    pub fn choose(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if let Some(session) = self.listing.as_ref().map(|listing| listing.session) {
            if self.chosen.get(&session) != Some(&path) {
                self.forget_decision();
            }
            self.chosen.insert(session, path);
            self.diff.reset_scroll();
            self.read_diff(cx);
            cx.notify();
        }
    }

    pub fn is_git(&self) -> bool {
        self.tracking() == Tracking::Git
    }

    /// Whether the listed project is in Git; untracked while nothing is listed.
    fn tracking(&self) -> Tracking {
        self.listing
            .as_ref()
            .and_then(|listing| listing.tracking.ok())
            .unwrap_or(Tracking::Untracked)
    }
}
