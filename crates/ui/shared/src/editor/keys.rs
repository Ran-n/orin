// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 17:39:10.329295
//+ Revised: 	2026/11/24 07:49:09.315250
// -----------------------------------------------------------------------------

//! Keys in a text editor: moving the caret, editing, line commands, the clipboard and history,
//! and explicit save/submit actions. A file gets the full set; a prompt (the agent composer, a
//! field) gets the moves, word deletion and the clipboard, but none of the file-only commands, and
//! Tab leaves it.

mod clipboard;
mod edit;
mod lines;
mod mouse;
mod navigate;

use super::{CaretEnd, TextEditor};
use crate::controls::focus_by_tab;
use gpui::{App, Context, KeyDownEvent, Modifiers, Window};

/// One key press, as the handlers read it.
#[derive(Clone, Copy)]
struct Press<'a> {
    key: &'a str,
    shift: bool,
    /// Ctrl, or Cmd on macOS, without Alt: Windows reports AltGr as Ctrl+Alt, and on many
    /// keyboards AltGr with a letter types a character, which no shortcut may take.
    command: bool,
    alt: bool,
}

impl<'a> Press<'a> {
    fn new(key: &'a str, modifiers: Modifiers) -> Self {
        Self {
            key,
            shift: modifiers.shift,
            command: (modifiers.control || modifiers.platform) && !modifiers.alt,
            alt: modifiers.alt,
        }
    }
}

impl TextEditor {
    pub fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        // Keys typed in the find bar's fields bubble up here; they are the fields' own.
        if !self.focus.is_focused(window) {
            return;
        }
        if self.leave_prompt(event, window, cx) || self.find_key(event, window, cx) {
            return cx.stop_propagation();
        }
        let press = Press::new(&event.keystroke.key, event.keystroke.modifiers);
        let handled = self.line_command(press, cx)
            || (press.command && self.shortcut(press, cx))
            || self.navigate(press, cx)
            || self.edit(press, cx);
        if handled {
            cx.stop_propagation();
        }
    }

    /// Tab and Shift+Tab in a prompt or a field: the next or previous control. A file keeps them,
    /// to indent.
    fn leave_prompt(&self, event: &KeyDownEvent, window: &mut Window, cx: &mut App) -> bool {
        !self.is_file() && focus_by_tab(event, window, cx)
    }

    /// Whether this editor holds a file, which gets the file-only commands.
    fn is_file(&self) -> bool {
        self.document().is_some()
    }

    /// Put the caret at `position`, selecting nothing.
    fn move_caret(&mut self, position: usize, cx: &mut Context<Self>) {
        self.anchor = position;
        self.select(position..position, cx);
    }

    /// Move the caret to `position`, selecting from the anchor to it (Shift with a move).
    fn extend_selection(&mut self, position: usize, cx: &mut Context<Self>) {
        let range = self.buffer().selection();
        if range.is_empty() {
            self.anchor = range.start;
        }
        let caret_end = CaretEnd::of(position, self.anchor);
        self.select(position.min(self.anchor)..position.max(self.anchor), cx);
        self.caret_end = caret_end;
    }
}
