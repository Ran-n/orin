/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 05:41:50.394745
+ Revised: 	2026/12/02 16:35:29.044147
*/

//! The command menu at work: which rows it shows, the keys it and the mention menu take from the
//! message box while open, and what picking a command does to the draft.
//!
//! Doesn't own: the matching rules (`commands.rs`) or how the menu is drawn
//! (`agent_layout/command_menu.rs`).

use super::{
    AgentView,
    commands::{Move, typed_command},
};
use gpui::{App, Context, KeyDownEvent, Window};

impl AgentView {
    /// The rows of the open command menu, as indices into the agent's commands; `None` while closed.
    pub fn command_rows(&self, cx: &App) -> Option<Vec<usize>> {
        let draft = self.composer.read(cx).buffer().text();
        self.command_menu.rows(&self.snapshot.commands, draft)
    }

    /// What the open menu filters by: the text typed after `/`, or nothing for the whole list.
    pub fn command_filter<'a>(&self, cx: &'a App) -> Option<&'a str> {
        self.command_menu
            .filter(self.composer.read(cx).buffer().text())
    }

    /// Which row of `rows` is highlighted.
    pub fn highlighted_command(&self, rows: &[usize]) -> usize {
        self.command_menu
            .highlighted_row(&self.snapshot.commands, rows)
    }

    /// Up, Down, Enter, Tab and Escape in the message box while a menu is open (the commands' or
    /// the mentions'): they move, pick and close instead of reaching the box, so a half-typed name
    /// is never sent.
    pub(crate) fn menu_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let keystroke = &event.keystroke;
        if keystroke.modifiers.modified() || !self.composer.read(cx).focus.is_focused(window) {
            return;
        }
        let key = keystroke.key.as_str();
        let taken = if self.command_rows(cx).is_some() {
            self.command_key(key, window, cx)
        } else if self.mention_paths(cx).is_some() {
            self.mention_key(key, window, cx)
        } else if key == "escape" {
            self.escape_pressed(cx)
        } else {
            false
        };
        if taken {
            cx.stop_propagation();
            cx.notify();
        }
    }

    /// A key in the open command menu; `false` for one it leaves to the box.
    fn command_key(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let rows = self.command_rows(cx).unwrap_or_default();
        match key {
            "up" => self.step_command(&rows, Move::Up),
            "down" => self.step_command(&rows, Move::Down),
            "enter" | "tab" => self.pick_highlighted(&rows, window, cx),
            "escape" => self.dismiss_commands(cx),
            _ => return false,
        }
        true
    }

    /// A key in the open mention menu; `false` for one it leaves to the box. With nothing listed
    /// yet, Enter and Tab do nothing rather than send.
    fn mention_key(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let paths = self.mention_paths(cx).unwrap_or_default();
        match key {
            "up" => self.step_mention(&paths, Move::Up),
            "down" => self.step_mention(&paths, Move::Down),
            "enter" | "tab" => {
                if let Some(path) = paths.get(self.highlighted_mention(&paths)) {
                    self.pick_mention(path, window, cx);
                }
            }
            "escape" => self.dismiss_mentions(cx),
            _ => return false,
        }
        true
    }

    fn step_command(&mut self, rows: &[usize], way: Move) {
        let row = self.command_menu.step(&self.snapshot.commands, rows, way);
        self.command_scroll.scroll_to_item(row);
    }

    /// Enter or Tab: the highlighted command; with nothing matching, nothing happens.
    fn pick_highlighted(&mut self, rows: &[usize], window: &mut Window, cx: &mut Context<Self>) {
        if let Some(&index) = rows.get(self.highlighted_command(rows)) {
            self.pick_command(index, window, cx);
        }
    }

    fn dismiss_commands(&mut self, cx: &App) {
        let draft = self.composer.read(cx).buffer().text().to_owned();
        self.command_menu.dismiss(&draft);
    }

    /// Put `/name ` in the box with the caret after it, in place of the `/…` typed (or before
    /// other text, from the `/` button), and show the command's input hint until the user types.
    pub fn pick_command(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(command) = self.snapshot.commands.get(index).cloned() else {
            return;
        };
        let inserted = format!("/{} ", command.name);
        let draft = self.composer.read(cx).buffer().text().to_owned();
        let replaced = if typed_command(&draft).is_some() || draft.trim().is_empty() {
            0..draft.len()
        } else {
            0..0
        };
        let text = self.composer.update(cx, |editor, cx| {
            editor.replace(replaced, &inserted, cx);
            editor.anchor = editor.buffer().selection().end;
            editor.ghost = command.hint.clone();
            editor.buffer().text().to_owned()
        });
        self.command_menu.picked(&text, command.hint.as_deref());
        window.focus(&self.composer.read(cx).focus);
        cx.notify();
    }

    /// The `/` button: an empty box gets a `/`, which opens the menu as typing one does; other
    /// text keeps its place and the menu lists every command.
    pub fn open_commands(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let draft = self.composer.read(cx).buffer().text().to_owned();
        if draft.trim().is_empty() {
            self.composer.update(cx, |editor, cx| {
                editor.replace(0..draft.len(), "/", cx);
                editor.anchor = 1;
            });
        } else {
            self.command_menu.list_all(&draft);
        }
        window.focus(&self.composer.read(cx).focus);
        cx.notify();
    }

    /// The draft changed: the menu forgets choices made for another text, and a command's hint
    /// goes once the user types.
    pub(super) fn draft_changed(&mut self, cx: &mut Context<Self>) {
        let draft = self.composer.read(cx).buffer().text().to_owned();
        if self.command_menu.draft_changed(&draft) {
            self.composer.update(cx, |editor, cx| {
                editor.ghost = None;
                cx.notify();
            });
        }
        self.mention_draft_changed(cx);
    }
}
