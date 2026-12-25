// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 12:23:29.106016
//+ Revised: 	2026/11/26 23:09:58.451585
// -----------------------------------------------------------------------------

//! Reading the folder in the background: the folders the tree shows and its Git status. A folder
//! that is gone leaves the tree quietly; any other failure is shown.

use super::{GitAnswer, ProjectModel, folder_state::Unreadable, in_flight::Asked};
use crate::{
    events::{Event, EventSender},
    project_errors::answered,
    shared::SharedAccess,
};
use gpui::{App, Context};
use orin_process::outcome;
use orin_project::{Entry, GitStatus, Project, ProjectError};
use std::{
    io::ErrorKind,
    path::{Path, PathBuf},
};

impl ProjectModel {
    /// Read again what the tree shows: the root, every folder open in it, and the Git status.
    pub fn reload_tree(&mut self, cx: &mut Context<Self>) {
        if self.project.is_none() {
            return;
        }
        let mut folders = vec![PathBuf::new()];
        folders.extend(self.visible_folders(cx));
        self.load_folders(folders, cx);
        self.load_git_status(cx);
    }

    /// Open or close the folder at `path`; an opened folder is read, with the open ones inside it
    /// that it brings back into view.
    pub fn toggle_folder(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let opened = self.edit_settings(cx, |settings| {
            let open = settings.expanded_folders.contains(&path);
            if open {
                settings.expanded_folders.retain(|folder| *folder != path);
            } else {
                settings.expand_folder(path.clone());
            }
            !open
        });
        if opened {
            let mut shown = self.visible_folders(cx);
            shown.retain(|folder| folder.starts_with(&path));
            self.load_folders(shown, cx);
        }
        cx.notify();
    }

    /// The open folders the tree shows: those inside no closed folder.
    pub(super) fn visible_folders(&self, cx: &App) -> Vec<PathBuf> {
        let open = &self.settings(cx).expanded_folders;
        let shown = |folder: &&PathBuf| {
            folder
                .ancestors()
                .skip(1)
                .filter(|parent| !parent.as_os_str().is_empty())
                .all(|parent| open.iter().any(|folder| folder == parent))
        };
        open.iter().filter(shown).cloned().collect()
    }

    /// Read the branch and changed files in the background.
    pub fn load_git_status(&mut self, cx: &mut Context<Self>) {
        let Some(project) = self.project.clone() else {
            return;
        };
        if !self.in_flight.start_git() {
            return;
        }
        let sender = self.sender.clone();
        let generation = self.generation;
        // Asked again once the changes next settle; a first read refused says so meanwhile where
        // the status would show.
        if !self.try_submit(move || send_git(&project, &sender, generation), cx) {
            self.in_flight.finish_git();
            if self.git_answer == GitAnswer::Awaited {
                self.git_answer = GitAnswer::Refused;
            }
            self.reread_later(cx);
        }
    }

    pub fn load_directory(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.load_folders(vec![path], cx);
        cx.notify();
    }

    /// List `paths` in one background job, in order, so a tree with many open folders takes one
    /// place in the workers' queue.
    pub(super) fn load_folders(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        let Some(project) = self.project.clone() else {
            return;
        };
        let paths = self.in_flight.start_folders(paths);
        if paths.is_empty() {
            return;
        }
        let sender = self.sender.clone();
        let generation = self.generation;
        let asked = paths.clone();
        let job = move || {
            for path in paths {
                send_listing(&project, &sender, generation, path);
            }
        };
        if !self.submit(job, cx) {
            for path in asked {
                self.in_flight.finish_folder(&path);
            }
            self.reread_later(cx);
        }
    }

    pub fn git_checked(
        &mut self,
        result: Result<Option<GitStatus>, ProjectError>,
        cx: &mut Context<Self>,
    ) {
        let asked = self.in_flight.finish_git();
        let failed_before = self.git_answer == GitAnswer::Failed;
        self.git_answer = match result {
            Ok(_) => GitAnswer::Arrived,
            Err(_) => GitAnswer::Failed,
        };
        // On a busy machine Git runs out of time, and nothing else would ask until the next change
        // on disk: it is asked once more. One that fails again is left at that.
        if self.git_answer == GitAnswer::Failed && !failed_before {
            self.reread_later(cx);
        }
        self.git = result.unwrap_or_else(|error| {
            // Decorations are optional: the status bar says Git is unavailable.
            tracing::warn!(target: "orin::project", %error, "Git status unavailable");
            None
        });
        if asked == Asked::AgainSince {
            self.load_git_status(cx);
        }
        cx.notify();
    }

    pub fn directory_listed(
        &mut self,
        path: PathBuf,
        result: Result<Vec<Entry>, ProjectError>,
        cx: &mut Context<Self>,
    ) {
        let asked = self.in_flight.finish_folder(&path);
        let root = path.as_os_str().is_empty();
        if root {
            self.root_listed = result.is_ok();
        }
        match result {
            Ok(entries) => {
                self.entries.insert(path.clone(), entries);
                self.folder_readable(&path, cx);
            }
            Err(error) => self.folder_unreadable(&path, &error, cx),
        }
        let still_shown = root || self.settings(cx).expanded_folders.contains(&path);
        if asked == Asked::AgainSince && still_shown {
            self.load_folders(vec![path], cx);
        }
        cx.notify();
    }

    /// The folder at `path` was read: what the banner said of it goes, unless another folder has
    /// the same to say.
    fn folder_readable(&mut self, path: &Path, cx: &mut Context<Self>) {
        if let Some(why) = self.unreadable.remove(path) {
            self.unreadable_said(why.banner, cx);
        }
    }

    /// The folders listed are let go: what the banner said of any that couldn't be read goes.
    pub(super) fn unreadable_forgotten(&mut self, cx: &mut Context<Self>) {
        let said = std::mem::take(&mut self.unreadable);
        for why in said.into_values() {
            self.clear_error_saying(why.banner, cx);
        }
    }

    /// What the banner said of a folder no longer unreadable goes, unless another folder still
    /// has the same to say.
    fn unreadable_said(&mut self, banner: &'static str, cx: &mut Context<Self>) {
        let mut others = self.unreadable.values();
        if !others.any(|other| other.banner == banner) {
            self.clear_error_saying(banner, cx);
        }
    }

    /// The folder at `path` could not be read. Every refresh reads it again, so the banner says so
    /// only when the reason is new; the folder's own place says it for as long as it lasts.
    fn folder_unreadable(&mut self, path: &Path, error: &ProjectError, cx: &mut Context<Self>) {
        let why = Unreadable::of(error);
        let root = path.as_os_str().is_empty();
        if !root && is_gone(error) {
            return self.folder_gone(path, cx);
        }
        let before = self.unreadable.insert(path.to_owned(), why);
        if before == Some(why) {
            tracing::debug!(target: "orin::project", %error, "an open folder still can't be read");
        } else {
            self.show_project_error(error, cx);
        }
    }

    /// The folder at `path` was deleted, moved or replaced by a file: what was said of it and the
    /// folders inside it goes, and, once the root is listed, they close. Nothing is wrong, so
    /// nothing is said.
    fn folder_gone(&mut self, path: &Path, cx: &mut Context<Self>) {
        tracing::debug!(target: "orin::project", "an open folder is gone");
        let gone: Vec<_> = self
            .unreadable
            .extract_if(.., |folder, _| folder.starts_with(path))
            .map(|(_, why)| why.banner)
            .collect();
        for banner in gone {
            self.unreadable_said(banner, cx);
        }
        if !self.root_listed {
            return;
        }
        self.entries.retain(|folder, _| !folder.starts_with(path));
        let open = &self.settings(cx).expanded_folders;
        if open.iter().any(|folder| folder.starts_with(path)) {
            self.edit_settings(cx, |settings| {
                let folders = &mut settings.expanded_folders;
                folders.retain(|folder| !folder.starts_with(path));
            });
        }
    }
}

/// Whether listing a folder failed because there is no such folder any more.
fn is_gone(error: &ProjectError) -> bool {
    match error {
        ProjectError::NotDirectory => true,
        ProjectError::Io { source, .. } => {
            matches!(
                source.kind(),
                ErrorKind::NotFound | ErrorKind::NotADirectory
            )
        }
        _ => false,
    }
}

/// Reads the Git status on the worker thread, and sends it to the workspace. A panic answers too:
/// the model waits for this read before it makes another.
fn send_git(project: &Project, sender: &EventSender, generation: u64) {
    let result = outcome("Git status", || project.git_status())
        .unwrap_or_else(|panicked| Err(ProjectError::Git(panicked.to_string())));
    let checked = Event::Git {
        generation,
        result: Box::new(result),
    };
    if sender.send(checked).is_err() {
        tracing::debug!("Workspace closed during Git status");
    }
}

/// Lists the folder at `path` on the worker thread, and sends the listing to the workspace. A
/// panic answers too, as for [`send_git`].
fn send_listing(project: &Project, sender: &EventSender, generation: u64, path: PathBuf) {
    let result = answered("folder listing", &path, || project.list_dir(&path));
    let listed = Event::Directory {
        generation,
        path,
        result,
    };
    if sender.send(listed).is_err() {
        tracing::debug!("Workspace closed during directory load");
    }
}
