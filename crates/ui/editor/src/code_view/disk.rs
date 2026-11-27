// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 12:23:28.486638
//+ Revised: 	2026/11/26 21:39:42.531799
// -----------------------------------------------------------------------------

//! The open file changed on disk: take the new text in place, or keep unsaved edits and say so
//! once. A file that can't be read is said once too, and read again when it can be.

use super::CodeView;
use crate::{
    code_view::Answer,
    events::Event,
    project_errors::{answered, project_error_message},
    shared::SharedAccess,
};
use gpui::{Context, EventEmitter};
use orin_project::{FileContent, Project, ProjectError};
use orin_settings::ViewerMode;
use std::path::Path;

mod conflict;

/// The banner that a file changed under unsaved edits went with this view's conflict. Every
/// editor group shares it, so another one may still need it.
pub struct ConflictOver;

impl EventEmitter<ConflictOver> for CodeView {}

/// The answer to a check of the open file: its text as it is on disk now, or why it can't be read.
fn observed_event(project: &Project, path: &Path, generation: u64, group: usize) -> Event {
    Event::FileObserved {
        generation,
        group,
        result: answered("file check", path, || project.read_file(path)),
    }
}

/// What became of the open file on disk since the editor read or saved it.
#[derive(Clone, Copy)]
enum OnDisk {
    Same,
    /// Written again, byte for byte as it was.
    Rewritten,
    Changed,
}

fn on_disk(original: &FileContent, file: &FileContent) -> OnDisk {
    if original.is_same_as(file) {
        OnDisk::Same
    } else if original.holds_same_as(file) {
        OnDisk::Rewritten
    } else {
        OnDisk::Changed
    }
}

impl CodeView {
    /// The folder changed on disk: check the open file, and read its diff again.
    pub(super) fn changed_on_disk(&mut self, cx: &mut Context<Self>) {
        self.observe_file(cx);
        if self.viewer_mode(cx) != ViewerMode::File {
            self.refresh_selected_file(cx);
        }
    }

    /// Read what is shown again, as asked for by hand. An editor keeps what it holds: its file is
    /// checked as when the folder changes, unless a save on its way would be found as a change.
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.viewer_mode(cx) != ViewerMode::File {
            // The diff shown stays until the new one arrives, also while no worker takes it.
            self.refresh_selected_file(cx);
        } else if self.editor.is_none() {
            self.load_selected_file(cx);
        } else if !self.saving(cx) {
            self.observe_file(cx);
        }
    }

    /// Read the open file to see whether it changed outside the editor.
    fn observe_file(&mut self, cx: &mut Context<Self>) {
        let Some((project, path)) = self.project_and_open_file(cx) else {
            return;
        };
        let (generation, group) = (self.showing.document_generation, self.showing.group);
        let sender = self.sender.clone();
        let started = self.try_submit(
            move || {
                let observed = observed_event(&project, &path, generation, group);
                if sender.send(observed).is_err() {
                    tracing::debug!("Workspace closed during file observation");
                }
            },
            cx,
        );
        // Checked again once the folder's changes next settle.
        if !started {
            self.project.update(cx, |model, cx| model.reread_later(cx));
        }
    }

    pub fn observed_file(
        &mut self,
        result: Result<FileContent, ProjectError>,
        cx: &mut Context<Self>,
    ) {
        match result {
            Ok(file) => {
                self.readable_again(cx);
                self.react_to_disk(file, cx);
            }
            Err(error) => self.unreadable_now(&error, cx),
        }
        cx.notify();
    }

    /// The open file could not be read. Every change in the folder checks it again, so the banner
    /// says so only when that is new.
    fn unreadable_now(&mut self, error: &ProjectError, cx: &mut Context<Self>) {
        let message = project_error_message(error);
        let found = self.open_file(cx).cloned().map(|path| (path, message));
        // Said again when another message took its place, once the banner is free for it.
        let displaced = self.banner_ours(cx) && self.take_displaced(message, cx);
        let known = self.shows_failure(message) || (self.showing.unreadable == found && !displaced);
        self.showing.unreadable = found;
        // A refused read said to choose the file again; why it can't be read takes its place.
        if self.shows_failure(super::file_io::READ_REFUSED) {
            self.set_content(message, Answer::Failed);
        }
        if known {
            tracing::debug!(target: "orin::desktop", %error, "the open file still can't be read");
        } else {
            self.show_project_error(error, cx);
        }
    }

    /// The open file can be read: the banner stops saying it can't, and a view that shows why it
    /// couldn't reads it.
    fn readable_again(&mut self, cx: &mut Context<Self>) {
        if let Some((_, message)) = self.showing.unreadable.take() {
            self.clear_error_saying(message, cx);
        }
        self.conflict_displaced(cx);
        let waits = self.editor.is_none() && self.viewer_mode(cx) == ViewerMode::File;
        if waits && self.answer == Answer::Failed {
            self.failure_over(cx);
            self.load_selected_file(cx);
        }
    }

    /// Compare the file on disk with the editor's copy: a change under unsaved edits is a
    /// conflict, a change with none is taken in place, so the keyboard, the selection, what can be
    /// undone and the find bar stay.
    pub(super) fn react_to_disk(&mut self, file: FileContent, cx: &mut Context<Self>) {
        let Some(editor) = self.editor.clone() else {
            return;
        };
        let view = editor.read(cx);
        let Some(document) = view.document() else {
            return;
        };
        let found = on_disk(document.original(), &file);
        let (dirty, saving) = (view.dirty(), view.saving);
        match found {
            OnDisk::Same => self.took_disk_text(cx),
            // What a save under way wrote is for its own answer to say.
            OnDisk::Rewritten | OnDisk::Changed if saving => {}
            OnDisk::Changed if dirty => self.mark_conflict(file, cx),
            OnDisk::Rewritten => {
                self.took_disk_text(cx);
                editor.update(cx, |editor, cx| editor.accept_rewritten(file, cx));
            }
            OnDisk::Changed => {
                self.took_disk_text(cx);
                editor.update(cx, |editor, cx| editor.reload_from_disk(file, cx));
            }
        }
    }

    /// What was said of a file that couldn't be read goes once another is shown, or none.
    pub(super) fn unreadable_gone(&mut self, cx: &mut Context<Self>) {
        let open = self.open_file(cx).cloned();
        let said = self.showing.unreadable.as_ref();
        if said.is_some_and(|(path, _)| Some(path) != open.as_ref())
            && let Some((_, message)) = self.showing.unreadable.take()
        {
            self.clear_error_saying(message, cx);
        }
    }
}
