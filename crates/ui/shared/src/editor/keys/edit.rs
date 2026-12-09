/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 22:27:52.307999
+ Revised: 	2026/12/02 16:35:30.613671
*/

//! Enter, Tab and deletion. In a file, Enter keeps the indentation (one more level after an
//! opener), Tab indents a multi-line selection, Shift+Tab outdents, and Backspace between an empty
//! pair deletes both. Ctrl+Backspace / Ctrl+Delete delete to the word's start / end everywhere.

use super::{Press, TextEditor};
use crate::editor::{
    EditorAction,
    motion::{next, previous},
};
use gpui::Context;
use orin_editor::{
    delete_pair, indent_lines, indent_unit, line_ending, new_line_indent, outdent_lines, word_left,
    word_right,
};
use orin_settings::SendKey;

impl TextEditor {
    /// Whether Enter, with the modifiers of `press`, submits the prompt: plain Enter by default,
    /// Ctrl+Enter (Cmd+Enter on macOS) once the owner chooses it.
    fn submits(&self, press: &Press) -> bool {
        match self.send_key {
            SendKey::Enter => !press.shift,
            SendKey::CtrlEnter => press.command && !press.shift,
        }
    }

    pub(super) fn edit(&mut self, press: Press, cx: &mut Context<Self>) -> bool {
        match press.key {
            "enter" if !self.is_file() && self.submits(&press) => cx.emit(EditorAction::Submit),
            "enter" => self.new_line(cx),
            "tab" if press.shift && self.is_file() => self.outdent(cx),
            "tab" if !press.shift && self.is_file() => self.tab(cx),
            "backspace" | "delete" => self.delete(press, cx),
            _ => return false,
        }
        true
    }

    /// The line break typed and pasted text gets: the one the file uses, or a prompt's plain one.
    pub(super) fn line_break(&self) -> &'static str {
        if self.is_file() {
            line_ending(self.buffer().text())
        } else {
            "\n"
        }
    }

    fn new_line(&mut self, cx: &mut Context<Self>) {
        let text = self.buffer().text();
        let selection = self.buffer().selection();
        let newline = self.line_break();
        let indent = if self.is_file() {
            new_line_indent(text, selection.start, indent_unit(text))
        } else {
            String::new()
        };
        self.replace(selection, &format!("{newline}{indent}"), cx);
    }

    fn tab(&mut self, cx: &mut Context<Self>) {
        let text = self.buffer().text();
        let selection = self.buffer().selection();
        let unit = indent_unit(text);
        if text[selection.clone()].contains('\n') {
            let edit = indent_lines(text, &selection, unit);
            self.apply(&edit, cx);
        } else {
            self.replace(selection, unit, cx);
        }
    }

    fn outdent(&mut self, cx: &mut Context<Self>) {
        let edit = outdent_lines(self.buffer().text(), &self.buffer().selection());
        self.apply(&edit, cx);
    }

    fn delete(&mut self, press: Press, cx: &mut Context<Self>) {
        let selection = self.buffer().selection();
        // A selection is deleted whole, whichever end the caret is at.
        if !selection.is_empty() {
            return self.replace(selection, "", cx);
        }
        let backwards = press.key == "backspace";
        if backwards
            && self.is_file()
            && !press.command
            && let Some(edit) = delete_pair(self.buffer().text(), selection.start)
        {
            return self.apply(&edit, cx);
        }
        let range = self.deleted_range(press);
        self.replace(range, "", cx);
    }

    /// What Backspace or Delete removes from the caret: a character, or with Ctrl up to the
    /// word's start or end.
    fn deleted_range(&self, press: Press) -> std::ops::Range<usize> {
        let text = self.buffer().text();
        let cursor = self.caret();
        match (press.key == "backspace", press.command) {
            (true, true) => word_left(text, cursor)..cursor,
            (true, false) => previous(text, cursor)..cursor,
            (false, true) => cursor..word_right(text, cursor),
            (false, false) => cursor..next(text, cursor),
        }
    }
}
