// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 12:49:01.156857
//+ Revised: 	2026/11/27 02:58:40.307747
// -----------------------------------------------------------------------------

//! Reading the open file or its diff, and writing the edited file, off the UI thread. An answer
//! for an earlier request is dropped by the window, by its generation.

use super::{Answer, CodeView};
use crate::{
    editor::TextEditor,
    events::{Event, EventSender},
    project_errors::answered,
    shared::SharedAccess,
};
use gpui::{App, Context, Entity};
use orin_project::{DiffChanges, FileContent, Project};
use orin_settings::ViewerMode;
use std::path::PathBuf;

/// Shown in place of a file or diff whose read could not be started.
pub(super) const READ_REFUSED: &str = "The workspace is busy. Select the file again.";
pub(super) const RELOAD_REFUSED: &str =
    "The workspace is busy, so the file wasn't reloaded. Reload it again in a moment.";

/// What became of a read asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ReadStart {
    Started,
    /// There is nothing to read, or unsaved edits hold the file.
    NotNeeded,
    /// The workers took no more work; the caller says so.
    Refused,
}

/// A read of the open file, or of its diff, for the worker to make.
struct ReadRequest {
    project: Project,
    path: PathBuf,
    mode: ViewerMode,
    generation: u64,
    group: usize,
}

impl ReadRequest {
    /// The answer to the read: the file's text, or its diff against the index or the last commit.
    fn event(&self) -> Event {
        let (generation, group) = (self.generation, self.group);
        if self.mode == ViewerMode::File {
            return Event::File {
                generation,
                group,
                result: answered("file read", &self.path, || {
                    self.project.read_file(&self.path)
                }),
            };
        }
        Event::Diff {
            generation,
            group,
            result: answered("file diff", &self.path, || {
                self.project.git_diff(&self.path, diff_changes(self.mode))
            }),
        }
    }
}

/// A save of the edited file for the worker to make: the file as last read and the text to
/// write over it.
struct SaveRequest {
    project: Project,
    original: FileContent,
    text: String,
    generation: u64,
    group: usize,
}

impl SaveRequest {
    /// The answer to the save: the file as it is on disk after it, or why it could not be written.
    fn event(&self) -> Event {
        Event::FileSaved {
            generation: self.generation,
            group: self.group,
            result: answered("file save", &self.original.relative_path, || {
                self.project.save_file(&self.original, &self.text)
            }),
        }
    }
}

/// Send a save's answer to the window. One that failed and finds the window gone is logged as an
/// error: nothing else would say the edit wasn't saved.
pub(super) fn send_save(sender: &EventSender, event: Event) {
    let failed = match &event {
        Event::FileSaved {
            result: Err(error), ..
        } => Some(error.to_string()),
        _ => None,
    };
    if sender.send(event).is_err() {
        match failed {
            Some(error) => {
                tracing::error!(target: "orin::editor", %error, "A file's save failed after the window closed")
            }
            None => tracing::debug!("Workspace closed during file save"),
        }
    }
}

impl CodeView {
    /// The project and the file this group shows, when both are known.
    pub(super) fn project_and_open_file(&self, cx: &App) -> Option<(Project, PathBuf)> {
        let project = self.project.read(cx).project.clone()?;
        let path = self.open_file(cx)?.clone();
        Some((project, path))
    }

    /// Read the open file or its diff, showing that it loads until it arrives, or that it can't be
    /// read now.
    /// `false` when the workers refused it: it is asked again once the folder's changes settle.
    pub fn load_selected_file(&mut self, cx: &mut Context<Self>) -> bool {
        let start = self.start_read(cx);
        // What was said of a file no longer shown goes, read or refused.
        self.unreadable_gone(cx);
        match start {
            // Read again or another file: what couldn't be read before is no longer said.
            ReadStart::Started => {
                self.failure_over(cx);
                self.await_answer();
            }
            ReadStart::NotNeeded => {}
            ReadStart::Refused => {
                // An answer still to come is to an earlier read, and why it failed is no news.
                self.showing.file_generation += 1;
                self.failure_over(cx);
                self.showing.shown = self.held_document(cx);
                self.set_content(READ_REFUSED, Answer::Failed);
                self.project.update(cx, |model, cx| model.reread_later(cx));
                cx.notify();
            }
        }
        start != ReadStart::Refused
    }

    /// What counts as shown when nothing could be read: nothing, so the next check for a changed
    /// document asks again; but the open document while the view holds its unsaved edits.
    fn held_document(&self, cx: &App) -> Option<(PathBuf, ViewerMode)> {
        let held = self.open_file(cx).filter(|_| self.editor_busy(cx))?;
        Some((held.clone(), self.viewer_mode(cx)))
    }

    /// Read the open file's diff again: the old one stays on screen, and its scroll position,
    /// until the new one arrives.
    pub(super) fn refresh_selected_file(&mut self, cx: &mut Context<Self>) {
        // Read again once the folder's changes next settle.
        if self.start_read(cx) == ReadStart::Refused {
            self.project.update(cx, |model, cx| model.reread_later(cx));
        }
    }

    /// Read the open file again to take its disk text over the editor's, unsaved edits included.
    /// The text comes in as one undo step, so Ctrl+Z brings the edits back.
    /// `true` when the read started.
    pub(super) fn request_reload(&mut self, cx: &mut Context<Self>) -> bool {
        let Some((project, path)) = self.project_and_open_file(cx) else {
            return false;
        };
        let generation = self.showing.file_generation + 1;
        let request = ReadRequest {
            project,
            path: path.clone(),
            mode: ViewerMode::File,
            generation,
            group: self.showing.group,
        };
        self.showing.reloading = self.submit_read(request, cx);
        if !self.showing.reloading {
            // Said only over an empty banner: a refusal said already stays this view's own.
            if self.error(cx).is_none() {
                self.say_own_refusal(RELOAD_REFUSED, cx);
            }
            return false;
        }
        self.showing.file_generation = generation;
        self.showing.shown = Some((path, ViewerMode::File));
        cx.notify();
        true
    }

    /// Start reading the open file or its diff, unless unsaved edits hold the file. The answer of a
    /// read that started is the one awaited.
    fn start_read(&mut self, cx: &mut Context<Self>) -> ReadStart {
        let mode = self.viewer_mode(cx);
        if mode == ViewerMode::File && self.editor_busy(cx) {
            return ReadStart::NotNeeded;
        }
        let Some((project, path)) = self.project_and_open_file(cx) else {
            return ReadStart::NotNeeded;
        };
        let shown = Some((path.clone(), mode));
        let generation = self.showing.file_generation + 1;
        let request = ReadRequest {
            project,
            path,
            mode,
            generation,
            group: self.showing.group,
        };
        if !self.submit_read(request, cx) {
            return ReadStart::Refused;
        }
        // Its answer is the one awaited now, whatever a reload asked for; a read that didn't start
        // leaves a reload on its way.
        self.showing.reloading = false;
        self.showing.file_generation = generation;
        self.showing.shown = shown;
        cx.notify();
        ReadStart::Started
    }

    /// Hand the read to the worker; `true` when it was started. Each caller says a refusal its own
    /// way.
    fn submit_read(&mut self, request: ReadRequest, cx: &mut Context<Self>) -> bool {
        let sender = self.sender.clone();
        self.try_submit(
            move || {
                if sender.send(request.event()).is_err() {
                    tracing::debug!("Workspace closed during file load");
                }
            },
            cx,
        )
    }

    pub fn save_editor(&mut self, cx: &mut Context<Self>) {
        let Some(editor) = self.editor.clone() else {
            return;
        };
        if self.submit_save(&editor, cx) {
            // A read still on its way may have read the file before the save writes it: its answer
            // is turned away, a reload's too.
            self.showing.file_generation += 1;
            self.showing.reloading = false;
            editor.update(cx, |editor, cx| {
                editor.saving = true;
                cx.notify();
            });
        }
    }

    /// Start writing the edited document to disk; `false` when there is no project, nothing
    /// unsaved is open, or the worker is busy.
    fn submit_save(&mut self, editor: &Entity<TextEditor>, cx: &mut Context<Self>) -> bool {
        let Some(project) = self.project.read(cx).project.clone() else {
            return false;
        };
        let Some((original, text)) = unsaved_text(editor.read(cx)) else {
            return false;
        };
        let sender = self.sender.clone();
        let request = SaveRequest {
            project,
            original,
            text,
            generation: self.showing.document_generation,
            group: self.showing.group,
        };
        self.submit(move || send_save(&sender, request.event()), cx)
    }
}

/// The file as last read and the text to write over it, when the editor holds unsaved edits and
/// no save is already on its way.
fn unsaved_text(editor: &TextEditor) -> Option<(FileContent, String)> {
    let document = editor
        .document()
        .filter(|_| !editor.saving && editor.dirty())?;
    Some((
        document.original().clone(),
        document.buffer().text().to_owned(),
    ))
}

/// The changes a diff viewer mode shows.
fn diff_changes(mode: ViewerMode) -> DiffChanges {
    if mode == ViewerMode::Staged {
        DiffChanges::Staged
    } else {
        DiffChanges::Unstaged
    }
}
