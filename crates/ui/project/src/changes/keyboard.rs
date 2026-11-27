// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 23:43:27.427978
//+ Revised: 	2026/11/24 07:48:53.361944
// -----------------------------------------------------------------------------

//! The changed files from the keyboard, as in the tree: Up, Down, Home and End move between rows,
//! Enter and Space show the row's diff, and Ctrl+Enter opens the file to edit it.
//!
//! The keys work only while the list itself has the keyboard (Tab brings it there). Doesn't own:
//! what showing a diff does (`changes.rs`).

use super::{ChangesEvent, ChangesView};
use crate::{
    controls::{RevealFocused, focus_by_tab},
    shared::SharedAccess,
};
use gpui::{Context, KeyDownEvent, Modifiers, Window};
use std::path::PathBuf;

/// What a key comes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
    /// Go to the row at this index.
    MoveTo(usize),
    ShowDiff,
    /// Open the file to edit it in its tab.
    OpenFile,
}

/// What `key` does from the row at `at` of `count`; `None` for a key the list has no use for.
fn act(key: &str, modifiers: Modifiers, at: usize, count: usize) -> Option<Act> {
    let last = count.checked_sub(1)?;
    if modifiers.modified() {
        return ctrl_enter(key, modifiers).then_some(Act::OpenFile);
    }
    Some(match key {
        "up" => Act::MoveTo(at.saturating_sub(1)),
        "down" => Act::MoveTo(last.min(at + 1)),
        "home" => Act::MoveTo(0),
        "end" => Act::MoveTo(last),
        "enter" | "space" => Act::ShowDiff,
        _ => return None,
    })
}

/// Whether the key is Ctrl+Enter alone, which opens the marked file to edit it.
fn ctrl_enter(key: &str, modifiers: Modifiers) -> bool {
    key == "enter"
        && modifiers.control
        && !(modifiers.alt || modifiers.shift || modifiers.platform || modifiers.function)
}

impl ChangesView {
    pub(super) fn key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if focus_by_tab(event, window, cx) {
            return cx.stop_propagation();
        }
        if self.closing(cx) {
            return;
        }
        let Some(at) = self.cursor_row() else {
            return;
        };
        match act(
            &event.keystroke.key,
            event.keystroke.modifiers,
            at,
            self.files.len(),
        ) {
            Some(Act::MoveTo(index)) => self.move_cursor(index, cx),
            Some(Act::ShowDiff) => self.choose(self.files[at].path.clone(), cx),
            Some(Act::OpenFile) => self.open_row(at, cx),
            None => return,
        }
        cx.stop_propagation();
    }

    /// Open the file of row `at` to edit it, unless it has been deleted.
    fn open_row(&mut self, at: usize, cx: &mut Context<Self>) {
        let path = self.files[at].path.clone();
        if self.openable(&path, cx) {
            cx.emit(ChangesEvent::Open(path));
        }
    }

    fn move_cursor(&mut self, index: usize, cx: &mut Context<Self>) {
        self.cursor = Some(self.files[index].path.clone());
        self.list_scroll.scroll_to_item(index);
        cx.notify();
    }

    /// Tab reached the list: the row the keys start from comes into view.
    pub(super) fn reveal_by_tab(
        &mut self,
        _: &RevealFocused,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The areas around the list answer it too.
        cx.propagate();
        if let Some(index) = self.cursor_row() {
            self.list_scroll.scroll_to_item(index);
            cx.notify();
        }
    }

    /// Where the keyboard is: the row last moved to, else the one whose diff is shown.
    pub(super) fn cursor_row(&self) -> Option<usize> {
        let row_of = |path: &PathBuf| self.files.iter().position(|file| file.path == *path);
        let chosen = self.chosen_file().map(|file| &file.path);
        let wanted = [self.cursor.as_ref(), chosen];
        wanted.into_iter().flatten().find_map(row_of)
    }
}

#[cfg(test)]
mod tests {
    use super::{Act, act};
    use gpui::Modifiers;

    #[test]
    fn unit_moves_stop_at_the_ends() {
        let cases = [
            ("up", 0, 0),
            ("up", 2, 1),
            ("down", 1, 2),
            ("down", 2, 2),
            ("home", 2, 0),
            ("end", 0, 2),
        ];
        for (key, at, expected) in cases {
            let plain = Modifiers::none();
            assert_eq!(
                act(key, plain, at, 3),
                Some(Act::MoveTo(expected)),
                "{key} {at}"
            );
        }
    }

    #[test]
    fn unit_an_empty_list_and_other_keys_do_nothing() {
        let plain = Modifiers::none();
        assert_eq!(act("down", plain, 0, 0), None);
        assert_eq!(act("x", plain, 0, 3), None);
        assert_eq!(act("enter", plain, 1, 3), Some(Act::ShowDiff));
        assert_eq!(act("space", plain, 1, 3), Some(Act::ShowDiff));
    }

    #[test]
    fn regression_ctrl_enter_opens_the_file_to_edit() {
        // Enter only showed the diff, so a keyboard user could not open a changed file at all.
        assert_eq!(
            act(
                "enter",
                Modifiers {
                    control: true,
                    ..Modifiers::none()
                },
                1,
                3
            ),
            Some(Act::OpenFile)
        );
        assert_eq!(
            act(
                "enter",
                Modifiers {
                    shift: true,
                    control: true,
                    ..Modifiers::none()
                },
                1,
                3
            ),
            None
        );
        assert_eq!(
            act(
                "down",
                Modifiers {
                    control: true,
                    ..Modifiers::none()
                },
                1,
                3
            ),
            None
        );
    }
}
