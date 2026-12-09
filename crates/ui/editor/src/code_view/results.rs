// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 12:23:28.702100
//+ Revised: 	2026/11/29 03:04:36.954208
// -----------------------------------------------------------------------------

//! Apply the results of reading, comparing and saving the open file.

use super::{Answer, CodeView};
use crate::{
    code_layout::NO_CHANGES,
    editor::{EditorAction, TextEditor},
    project_errors::{project_error_message, save_error_message},
    shared::SharedAccess,
};
use gpui::{App, AppContext, Context, Entity};
use orin_editor::{byte_to_utf16, utf16_to_byte};
use orin_project::{FileContent, ProjectError};

impl CodeView {
    pub fn file_loaded(
        &mut self,
        result: Result<FileContent, ProjectError>,
        cx: &mut Context<Self>,
    ) {
        let reloading = std::mem::take(&mut self.showing.reloading);
        match result {
            Ok(file) if reloading => self.reload_in_place(file, cx),
            Ok(file) if self.holds(&file, cx) => {
                self.set_content("", Answer::Arrived);
                self.react_to_disk(file, cx);
            }
            Ok(file) => {
                self.set_content("", Answer::Arrived);
                self.open_editor(file, cx);
            }
            // The editor is still there to see.
            Err(error) if reloading => self.reload_failed(&error, cx),
            Err(error) => self.read_failed(&error, cx),
        }
        cx.notify();
    }

    /// Whether the editor holds `file` already, with what was typed while it was read.
    fn holds(&self, file: &FileContent, cx: &App) -> bool {
        let editor = self.editor.as_ref().map(|editor| editor.read(cx));
        let document = editor.and_then(|editor| editor.document());
        document.is_some_and(|document| document.original().relative_path == file.relative_path)
    }

    /// The disk text replaces the editor's over its unsaved edits, which stay one undo step away.
    fn reload_in_place(&mut self, file: FileContent, cx: &mut Context<Self>) {
        let Some(editor) = self.editor.clone() else {
            return self.open_editor(file, cx);
        };
        // The editor drops its mark of a conflict as it takes the text: ask first.
        let held = self.holds_conflict(cx);
        editor.update(cx, |editor, cx| editor.reload_from_disk(file, cx));
        // A refused reload leaves the edits, and the conflict they are in.
        if !editor.read(cx).dirty() {
            if held {
                self.conflict_banner_over(cx);
            }
            self.took_disk_text(cx);
            self.edits_settled(cx);
        }
    }

    /// The disk's text couldn't be read for a reload: the banner says why, until the file is read
    /// again. A change on disk under unsaved edits still stands, and the banner it took is said
    /// again at the next check.
    fn reload_failed(&mut self, error: &ProjectError, cx: &mut Context<Self>) {
        let message = project_error_message(error);
        self.showing.unreadable = self.open_file(cx).cloned().map(|path| (path, message));
        self.show_project_error(error, cx);
    }

    /// Say why in the view too: the banner goes, and "Loading…" would stay. A diff is read again
    /// with every change on disk, so the banner doesn't repeat what the view already shows.
    fn read_failed(&mut self, error: &ProjectError, cx: &mut Context<Self>) {
        let message = project_error_message(error);
        let known = self.shows_failure(message);
        self.set_content(message, Answer::Failed);
        if known {
            tracing::debug!(target: "orin::desktop", %error, "what the view shows still can't be read");
        } else {
            self.show_project_error(error, cx);
        }
    }

    fn open_editor(&mut self, file: FileContent, cx: &mut Context<Self>) {
        self.conflict_over(cx);
        let controls = self.controls.clone();
        let path = file.relative_path.clone();
        let editor = cx.new(|cx| TextEditor::file(file, controls, cx));
        self.showing.document_generation += 1;
        let offset = self.settings(cx).document_cursor(self.showing.group);
        let line = self.settings(cx).scroll_line(&path);
        let last_find = self.settings(cx).find.clone();
        editor.update(cx, |editor, cx| {
            editor.last_find = last_find;
            place_cursor(editor, offset, cx);
            if let Some(line) = line {
                editor.open_at_line(line);
            }
        });
        Self::follow_editor(&editor, cx);
        self.editor = Some(editor);
    }

    /// Remember the cursor and the scrolling as they move, and save when the editor asks to.
    fn follow_editor(editor: &Entity<TextEditor>, cx: &mut Context<Self>) {
        cx.observe(editor, |view, editor, cx| {
            let cursor = editor.read(cx).buffer().selection().end;
            view.cursor_moved(cursor, cx);
            view.scrolled(&editor, cx);
            view.edits_undone(&editor, cx);
        })
        .detach();
        cx.subscribe(editor, |view, _, action, cx| match action {
            EditorAction::Save => view.save_editor(cx),
            EditorAction::FindChanged(find) => {
                view.shared.as_mut(cx).settings.find = find.clone();
                view.changed(cx);
            }
            EditorAction::Submit | EditorAction::PastedImage(_) => {}
        })
        .detach();
    }

    fn cursor_moved(&mut self, cursor: usize, cx: &mut Context<Self>) {
        if self.settings(cx).document_cursor(self.showing.group) == cursor {
            cx.notify();
            return;
        }
        *self
            .shared
            .as_mut(cx)
            .settings
            .document_mut(self.showing.group)
            .editor_cursor = cursor;
        self.changed(cx);
    }

    /// Remember which line `editor` shows its file from.
    fn scrolled(&self, editor: &Entity<TextEditor>, cx: &mut Context<Self>) {
        let editor = editor.read(cx);
        let Some((line, document)) = editor.first_visible_line().zip(editor.document()) else {
            return;
        };
        let path = document.original().relative_path.clone();
        if self.settings(cx).scroll_line(&path) != Some(line) {
            self.edit_settings(cx, |settings| settings.remember_scroll(&path, line));
        }
    }

    pub fn diff_loaded(&mut self, result: Result<String, ProjectError>, cx: &mut Context<Self>) {
        if result.is_ok() {
            self.failure_over(cx);
        }
        match result {
            Ok(diff) if diff.is_empty() => self.set_content(NO_CHANGES, Answer::NoChanges),
            Ok(diff) => self.set_content(diff, Answer::Arrived),
            Err(error) => self.read_failed(&error, cx),
        }
        cx.notify();
    }

    pub fn file_saved(
        &mut self,
        result: Result<FileContent, ProjectError>,
        cx: &mut Context<Self>,
    ) {
        let file = match result {
            Ok(file) => file,
            Err(error) => return self.save_failed(error, cx),
        };
        // A check begun before now may have read the file before the save wrote it.
        self.showing.document_generation += 1;
        // The editor drops its mark of a conflict as it takes the save: ask first.
        if self.holds_conflict(cx) {
            self.conflict_banner_over(cx);
        }
        if let Some(editor) = &self.editor {
            editor.update(cx, |editor, cx| editor.accept_saved(file, cx));
        }
        self.took_disk_text(cx);
        self.edits_settled(cx);
    }

    fn save_failed(&mut self, error: ProjectError, cx: &mut Context<Self>) {
        let conflict = matches!(error, ProjectError::Conflict);
        if let Some(editor) = &self.editor {
            editor.update(cx, |editor, cx| {
                editor.saving = false;
                // Another failure says nothing about a change on disk already known.
                if conflict {
                    editor.disk = editor.disk.with_conflict();
                }
                cx.notify();
            });
        }
        // Refused for a change on disk, it is the conflict, which an undo doesn't settle.
        self.showing.failed_save = (!conflict).then(|| save_error_message(&error));
        self.show_save_error(&error, cx);
    }
}

/// Put the cursor back where it was remembered, on a character boundary of this text.
fn place_cursor(editor: &mut TextEditor, remembered: usize, cx: &mut Context<TextEditor>) {
    let text = editor.buffer().text();
    let offset = utf16_to_byte(text, byte_to_utf16(text, remembered.min(text.len())));
    editor.select(offset..offset, cx);
}
