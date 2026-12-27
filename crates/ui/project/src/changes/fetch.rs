/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 14:53:55.149716
+ Revised: 	2026/12/27 04:09:29.284755
*/

//! Counting the listed files and reading the chosen one's diff, off the UI thread. An answer
//! for an earlier request (another agent, an older count) is dropped.

use super::{ChangedFile, ChangesView, Counting, DiffWords, Tracking};
use crate::{
    events::Event,
    project_errors::{answered, project_error},
    project_model::GitAnswer,
    sentence::Sentence,
    shared::SharedAccess,
    texts::changes as texts,
};
use gpui::Context;
use orin_project::{Project, ProjectError};
use std::path::PathBuf;

const NOT_READ: Sentence = Sentence(texts::diff_not_read);
const NOT_COUNTED: Sentence = Sentence(texts::not_counted);
const GIT_UNREADABLE: Sentence = Sentence(texts::git_unreadable);

/// Each reported file as a path in the project with its counts; files outside it are left out.
pub(super) fn count(
    project: &Project,
    reported: Vec<PathBuf>,
    tracking: Tracking,
) -> Result<Vec<ChangedFile>, ProjectError> {
    let files = inside_project(project, reported);
    match tracking {
        Tracking::Git => attach_git_changes(project, files),
        Tracking::Untracked => Ok(files),
    }
}

/// Each reported path as a changed file in the project; the ones outside it are logged and left
/// out.
fn inside_project(project: &Project, reported: Vec<PathBuf>) -> Vec<ChangedFile> {
    let mut files = Vec::new();
    for reported in reported {
        match project.reported_change(&reported) {
            Ok(path) => files.push(ChangedFile {
                gone: !project.contains_entry(&path),
                reported,
                path,
                change: None,
            }),
            Err(error) => {
                tracing::warn!(target: "orin::desktop", %error, "a reported change is outside the project")
            }
        }
    }
    files
}

/// Each file with its line counts against the last commit.
fn attach_git_changes(
    project: &Project,
    mut files: Vec<ChangedFile>,
) -> Result<Vec<ChangedFile>, ProjectError> {
    let paths: Vec<PathBuf> = files.iter().map(|file| file.path.clone()).collect();
    let stats = project.git_numstat_head(&paths)?;
    for (file, stat) in files.iter_mut().zip(stats) {
        file.change = stat.change;
    }
    Ok(files)
}

/// The diff against the last commit, or outside Git the file as it is.
pub(super) fn diff(
    project: &Project,
    path: &std::path::Path,
    tracking: Tracking,
) -> Result<String, ProjectError> {
    match tracking {
        Tracking::Git => project.git_diff_head(path),
        Tracking::Untracked => Ok(project.read_file(path)?.text),
    }
}

impl ChangesView {
    /// Count the listed files again, then read the chosen one's diff.
    pub(super) fn reread(&mut self, cx: &mut Context<Self>) {
        let Some(listing) = self.listing.clone() else {
            self.forget_files();
            cx.notify();
            return;
        };
        match listing.tracking {
            // Git's first answer is awaited; it lists the files when it arrives.
            Err(GitAnswer::Failed) => {
                self.forget_files();
                self.error = Some(GIT_UNREADABLE);
                cx.notify();
            }
            Err(GitAnswer::Refused) => {
                self.forget_files();
                self.error = Some(NOT_COUNTED);
                cx.notify();
            }
            Err(_) => self.forget_files(),
            Ok(tracking) => self.count_listed(listing.reported, tracking, cx),
        }
    }

    /// Count the listed files on the worker; once it was started, its answer is the one awaited.
    /// A refusal is said by the panel and asked again, not left in the window's banner.
    fn count_listed(&mut self, reported: Vec<PathBuf>, tracking: Tracking, cx: &mut Context<Self>) {
        let Some(project) = self.project.read(cx).project.clone() else {
            self.forget_files();
            cx.notify();
            return;
        };
        let generation = self.stats_generation + 1;
        let sender = self.sender.clone();
        let started = self.try_submit(
            move || {
                let started = std::time::Instant::now();
                let result = answered("change count", project.root(), || {
                    count(&project, reported, tracking)
                });
                tracing::debug!(
                    target: "orin::desktop",
                    generation,
                    ok = result.is_ok(),
                    elapsed_ms = started.elapsed().as_millis() as u64,
                    "changed files counted"
                );
                if sender.send(Event::ChangeStats { generation, result }).is_err() {
                    tracing::debug!(target: "orin::desktop", "the window closed while changes were counted");
                }
            },
            cx,
        );
        if started {
            self.stats_generation = generation;
            self.count_started();
        } else {
            self.count_refused(cx);
        }
    }

    /// A count started takes back what was said while none could: a refused count, or a Git
    /// read that hadn't answered.
    fn count_started(&mut self) {
        self.recount = false;
        if self.counting == Counting::Awaited {
            self.error = None;
        }
    }

    /// A count that couldn't start is asked again once the folder's changes next settle. With
    /// nothing counted before, the panel says so meanwhile, rather than loading forever.
    fn count_refused(&mut self, cx: &mut Context<Self>) {
        self.recount = true;
        self.project.update(cx, |model, cx| model.reread_later(cx));
        if self.counting == Counting::Awaited {
            self.error = Some(NOT_COUNTED);
            cx.notify();
        }
    }

    pub fn stats_loaded(
        &mut self,
        result: Result<Vec<ChangedFile>, ProjectError>,
        cx: &mut Context<Self>,
    ) {
        match result {
            Ok(files) => {
                self.files = files;
                self.counting = Counting::Done;
                self.count_asked_again = false;
                self.error = None;
                self.read_diff(cx);
            }
            Err(error) => {
                tracing::warn!(target: "orin::desktop", %error, "the changed files could not be counted");
                self.error = Some(project_error(&error));
                if !std::mem::replace(&mut self.count_asked_again, true) {
                    self.project.update(cx, |model, cx| model.reread_later(cx));
                }
            }
        }
        cx.notify();
    }

    pub(super) fn read_diff(&mut self, cx: &mut Context<Self>) {
        let (Some(file), Some(project)) = (
            self.chosen_file().cloned(),
            self.project.read(cx).project.clone(),
        ) else {
            self.show_diff(None, DiffWords::None, "");
            return;
        };
        // A diff read again stays until its answer; another file's never shows under this one's
        // name.
        let path = file.path.clone();
        if self.diff_of.as_ref() != Some(&path) || self.diff_text.is_empty() {
            self.error = None;
            self.diff_generation += 1;
            self.show_diff(Some(path), DiffWords::Loading, "");
        }
        // A diff shown before isn't read again either: it would pass for the current one.
        if self.submit_diff(file, project, cx) {
            if self.error == Some(NOT_READ) {
                self.error = None;
            }
        } else {
            self.error = Some(NOT_READ);
            self.project.update(cx, |model, cx| model.reread_later(cx));
        }
    }

    /// Read the chosen file's diff on the worker; `true` when it was started, its answer then
    /// being the one awaited.
    fn submit_diff(&mut self, file: ChangedFile, project: Project, cx: &mut Context<Self>) -> bool {
        let (generation, tracking) = (self.diff_generation + 1, self.tracking());
        let sender = self.sender.clone();
        let started = self.try_submit(
            move || {
                let started = std::time::Instant::now();
                let result = answered("changed file diff", project.root(), || {
                    diff(&project, &file.path, tracking)
                });
                tracing::debug!(
                    target: "orin::desktop",
                    generation,
                    ok = result.is_ok(),
                    elapsed_ms = started.elapsed().as_millis() as u64,
                    "changed file diff read"
                );
                if sender.send(Event::ChangeDiff { generation, result }).is_err() {
                    tracing::debug!(target: "orin::desktop", "the window closed while a diff was read");
                }
            },
            cx,
        );
        if started {
            self.diff_generation = generation;
        }
        started
    }

    pub fn diff_loaded(&mut self, result: Result<String, ProjectError>, cx: &mut Context<Self>) {
        match result {
            Ok(text) => {
                self.error = None;
                self.diff_asked_again = None;
                let words = match self.tracking() {
                    Tracking::Git => DiffWords::None,
                    Tracking::Untracked => DiffWords::AsItIs,
                };
                self.show_diff(self.diff_of.clone(), words, &text);
            }
            // Never a blank area: the reason takes the diff's place.
            Err(error) => {
                tracing::warn!(target: "orin::desktop", %error, "a changed file's diff could not be read");
                self.error = Some(project_error(&error));
                self.show_diff(self.diff_of.clone(), DiffWords::None, "");
                self.ask_for_the_diff_again(cx);
            }
        }
        cx.notify();
    }

    /// Read the diff that just failed once more when the project is next read: on a busy machine
    /// Git runs out of time, and nothing else would ask until the file changes. One that fails for
    /// good is left at that.
    fn ask_for_the_diff_again(&mut self, cx: &mut Context<Self>) {
        if self.diff_asked_again != self.diff_of {
            self.diff_asked_again = self.diff_of.clone();
            self.project.update(cx, |model, cx| model.reread_later(cx));
        }
    }
}
