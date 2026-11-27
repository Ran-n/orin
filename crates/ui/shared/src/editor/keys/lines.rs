// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:52.379121
//+ Revised: 	2026/11/18 18:40:15.116403
// -----------------------------------------------------------------------------

//! Line commands in a file, as VS Code binds them: Alt+↑/↓ move the lines, Shift+Alt+↑/↓ copy
//! them, Ctrl+Shift+K deletes them, Ctrl+L selects the line (again: the next one), and Ctrl+/
//! toggles a comment with the language's token. A prompt has none of them.

use super::{Press, TextEditor};
use gpui::Context;
use orin_editor::{
    LineDirection, comment_token, copy_lines, delete_lines, line_range_of, move_lines,
    toggle_comment,
};

impl TextEditor {
    pub(super) fn line_command(&mut self, press: Press, cx: &mut Context<Self>) -> bool {
        if !self.is_file() {
            return false;
        }
        if press.command && !press.shift && press.key == "l" {
            return self.select_line(cx);
        }
        let Some(edit) = self.line_edit(press) else {
            return false;
        };
        // At the first or last line, a move has nowhere to go: the key is still taken.
        if let Some(edit) = edit {
            self.apply(&edit, cx);
        }
        true
    }

    /// The change a line key asks for: `None` when the key is no line command, and `Some(None)`
    /// when it is one with nothing to change.
    fn line_edit(&self, press: Press) -> Option<Option<orin_editor::TextEdit>> {
        let text = self.buffer().text();
        let selection = self.buffer().selection();
        let direction = match press.key {
            "up" => Some(LineDirection::Up),
            "down" => Some(LineDirection::Down),
            _ => None,
        };
        Some(match (press.key, direction) {
            (_, Some(direction)) if press.alt && press.shift => {
                Some(copy_lines(text, &selection, direction))
            }
            (_, Some(direction)) if press.alt => move_lines(text, &selection, direction),
            ("k", _) if press.command && press.shift => Some(delete_lines(text, &selection)),
            ("/", _) if press.command => self.comment_edit(),
            _ => return None,
        })
    }

    fn comment_edit(&self) -> Option<orin_editor::TextEdit> {
        let language = self.comment_language()?;
        let token = comment_token(&language)?;
        Some(toggle_comment(
            self.buffer().text(),
            &self.buffer().selection(),
            token,
        ))
    }

    /// The language Ctrl+/ comments in: the highlighter's, or the file's extension.
    fn comment_language(&self) -> Option<String> {
        if let Some(highlighter) = &self.highlighter {
            return Some(highlighter.language().to_owned());
        }
        let path = self.document()?.path();
        Some(path.extension()?.to_string_lossy().into_owned())
    }

    /// Ctrl+L: select the caret's whole line with its line ending; pressed again, the selection
    /// grows by the next line.
    fn select_line(&mut self, cx: &mut Context<Self>) -> bool {
        let text = self.buffer().text();
        let selection = self.buffer().selection();
        let lines = line_range_of(text, &(selection.end..selection.end));
        let end = text[lines.end..]
            .find('\n')
            .map_or(text.len(), |index| lines.end + index + 1);
        let start = if selection.is_empty() {
            lines.start
        } else {
            selection.start
        };
        self.anchor = start;
        self.select(start..end, cx);
        true
    }
}
