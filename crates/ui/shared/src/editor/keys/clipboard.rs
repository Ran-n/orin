/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 22:27:52.236204
+ Revised: 	2026/12/02 16:35:30.583880
*/

//! Ctrl shortcuts: select all, the clipboard, undo/redo and save. With no selection, Ctrl+C and
//! Ctrl+X copy and cut the caret's whole line in a file, as VS Code does.

use super::{Press, TextEditor};
use crate::editor::EditorAction;
use gpui::{ClipboardEntry, ClipboardItem, Context};
use orin_editor::line_range_of;
use std::ops::Range;

impl TextEditor {
    pub(super) fn shortcut(&mut self, press: Press, cx: &mut Context<Self>) -> bool {
        match press.key {
            "a" => self.select_all(cx),
            "c" => self.copy(cx),
            "x" => self.cut(cx),
            // Ctrl+Shift+V is left to the workspace, which toggles the Markdown preview.
            "v" if !press.shift => self.paste(cx),
            "z" if press.shift => self.redo(cx),
            "z" => self.undo(cx),
            "y" => self.redo(cx),
            "s" if self.is_file() => cx.emit(EditorAction::Save),
            _ => return false,
        }
        true
    }

    /// Select the whole text from its start, so a following Shift move extends its end.
    fn select_all(&mut self, cx: &mut Context<Self>) {
        self.anchor = 0;
        self.select(0..self.buffer().text().len(), cx);
    }

    /// What Ctrl+C or Ctrl+X takes: the selection, or in a file with none, the caret's line with
    /// its line ending.
    fn clipboard_range(&self) -> Range<usize> {
        let selection = self.buffer().selection();
        if !selection.is_empty() || !self.is_file() {
            return selection;
        }
        let text = self.buffer().text();
        let line = line_range_of(text, &selection);
        let end = text[line.end..]
            .find('\n')
            .map_or(text.len(), |index| line.end + index + 1);
        line.start..end
    }

    /// A masked field's text never reaches the clipboard: copy and cut do nothing there.
    fn copy(&self, cx: &mut Context<Self>) {
        if self.is_masked() {
            return;
        }
        let copied = &self.buffer().text()[self.clipboard_range()];
        // With nothing to take, the clipboard keeps what it has.
        if copied.is_empty() {
            return;
        }
        cx.write_to_clipboard(ClipboardItem::new_string(copied.into()));
    }

    fn cut(&mut self, cx: &mut Context<Self>) {
        let range = self.clipboard_range();
        if range.is_empty() || self.is_masked() {
            return;
        }
        self.copy(cx);
        self.replace(range, "", cx);
    }

    fn paste(&mut self, cx: &mut Context<Self>) {
        let Some(item) = cx.read_from_clipboard() else {
            return;
        };
        // A screenshot tool may put text beside the picture: where images are taken, the picture wins.
        if self.takes_images
            && let Some(image) = pasted_image(&item)
        {
            cx.emit(EditorAction::PastedImage(image));
            return;
        }
        if let Some(text) = item.text() {
            let text = with_line_breaks(&text, self.line_break());
            self.replace(self.buffer().selection(), &text, cx);
        }
    }
}

/// The first image on the clipboard, if any.
fn pasted_image(item: &ClipboardItem) -> Option<gpui::Image> {
    item.entries().iter().find_map(|entry| match entry {
        ClipboardEntry::Image(image) => Some(image.clone()),
        ClipboardEntry::String(_) => None,
    })
}

/// `text` with every line break as `ending`: programs put theirs on the clipboard, not the file's.
fn with_line_breaks(text: &str, ending: &str) -> String {
    let plain = text.replace("\r\n", "\n").replace('\r', "\n");
    plain.replace('\n', ending)
}
