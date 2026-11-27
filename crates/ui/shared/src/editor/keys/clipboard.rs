// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:52.236204
//+ Revised: 	2026/11/25 19:51:06.952224
// -----------------------------------------------------------------------------

//! Ctrl shortcuts: select all, the clipboard, undo/redo and save. With no selection, Ctrl+C and
//! Ctrl+X copy and cut the caret's whole line in a file, as VS Code does.

use super::{Press, TextEditor};
use crate::editor::EditorAction;
use gpui::{ClipboardItem, Context};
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

    fn copy(&self, cx: &mut Context<Self>) {
        let copied = &self.buffer().text()[self.clipboard_range()];
        // With nothing to take, the clipboard keeps what it has.
        if copied.is_empty() {
            return;
        }
        cx.write_to_clipboard(ClipboardItem::new_string(copied.into()));
    }

    fn cut(&mut self, cx: &mut Context<Self>) {
        let range = self.clipboard_range();
        if range.is_empty() {
            return;
        }
        self.copy(cx);
        self.replace(range, "", cx);
    }

    fn paste(&mut self, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            let text = with_line_breaks(&text, self.line_break());
            self.replace(self.buffer().selection(), &text, cx);
        }
    }
}

/// `text` with every line break as `ending`: programs put theirs on the clipboard, not the file's.
fn with_line_breaks(text: &str, ending: &str) -> String {
    let plain = text.replace("\r\n", "\n").replace('\r', "\n");
    plain.replace('\n', ending)
}
