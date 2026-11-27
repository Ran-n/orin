// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 12:49:01.241563
//+ Revised: 	2026/11/26 22:40:10.487129
// -----------------------------------------------------------------------------

//! How the open file is shown: the viewer mode (file, unstaged or staged diff), the Markdown
//! preview, and the editor's undo and redo.

use super::CodeView;
use crate::shared::SharedAccess;
use gpui::{App, Context};
use orin_settings::ViewerMode;

impl CodeView {
    /// True when the selected file is Markdown and is shown rendered rather than as source.
    pub fn previewing_markdown(&self, cx: &App) -> bool {
        self.settings(cx).markdown_preview && self.can_preview_markdown(cx)
    }

    /// The preview applies to the file itself (not its diffs) when it is a Markdown file.
    pub fn can_preview_markdown(&self, cx: &App) -> bool {
        self.viewer_mode(cx) == ViewerMode::File
            && self
                .open_file(cx)
                .is_some_and(|path| orin_markdown::is_markdown(path))
    }

    pub fn toggle_markdown_preview(&mut self, cx: &mut Context<Self>) {
        if !self.can_preview_markdown(cx) || self.closing(cx) {
            return;
        }
        self.edit_settings(cx, |settings| {
            settings.markdown_preview = !settings.markdown_preview
        });
        self.changed(cx);
    }

    pub fn set_viewer_mode(&mut self, mode: ViewerMode, cx: &mut Context<Self>) {
        if self.viewer_mode(cx) == mode {
            return;
        }
        let group = self.showing.group;
        self.edit_settings(cx, |settings| {
            *settings.document_mut(group).viewer_mode = mode
        });
        self.diff.reset_scroll();
        self.changed(cx);
        if mode == ViewerMode::File && self.editor.is_some() {
            self.back_to_editor(cx);
            return;
        }
        self.load_selected_file(cx);
        cx.notify();
    }

    /// Show the editor that stayed open behind a diff. It is what's shown now, so a later check
    /// for a changed document doesn't read the file over it, and a diff still on its way is old.
    fn back_to_editor(&mut self, cx: &mut Context<Self>) {
        self.showing.file_generation += 1;
        self.showing.shown = self
            .open_file(cx)
            .cloned()
            .map(|path| (path, ViewerMode::File));
        cx.notify();
    }

    pub fn undo_edit(&mut self, cx: &mut Context<Self>) {
        if let Some(editor) = &self.editor {
            editor.update(cx, |editor, cx| editor.undo(cx));
        }
    }

    pub fn redo_edit(&mut self, cx: &mut Context<Self>) {
        if let Some(editor) = &self.editor {
            editor.update(cx, |editor, cx| editor.redo(cx));
        }
    }
}
