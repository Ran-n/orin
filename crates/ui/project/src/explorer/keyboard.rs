// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:24:14.661848
//+ Revised: 	2026/11/24 07:48:54.009309
// -----------------------------------------------------------------------------

//! The tree from the keyboard, as in VS Code: Up, Down, Home and End move between rows, Right opens
//! a folder or steps into it, Left closes it or steps out, Enter and Space open the row.
//!
//! The keys work only while the tree itself has the keyboard (Tab brings it there). They aren't
//! bindings of the keymap: the person can't change them, and it clears every binding but its own.
//! Doesn't own: what opening a row does (`explorer.rs`).

use super::{Explorer, TreeRow};
use crate::{
    controls::{RevealFocused, focus_by_tab},
    file_icons::FolderState,
    shared::SharedAccess,
};
use gpui::{App, Context, KeyDownEvent, Window};
use orin_project::Entry;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Step {
    Previous,
    Next,
    First,
    Last,
    Inward,
    Outward,
    Open,
}

impl Step {
    fn for_key(key: &str) -> Option<Self> {
        Some(match key {
            "up" => Self::Previous,
            "down" => Self::Next,
            "home" => Self::First,
            "end" => Self::Last,
            "right" => Self::Inward,
            "left" => Self::Outward,
            "enter" | "space" => Self::Open,
            _ => return None,
        })
    }
}

/// What a step comes to.
enum Act {
    /// Go to the row at this index.
    MoveTo(usize),
    /// Open or close the entry.
    Open(Entry),
}

/// The entry at `index`, and its depth.
fn entry_at<'a>(rows: &[TreeRow<&'a Entry>], index: usize) -> Option<(&'a Entry, usize)> {
    match rows.get(index) {
        Some(TreeRow::Entry(entry, depth)) => Some((entry, *depth)),
        _ => None,
    }
}

/// The nearest entry in `indexes`, notes passed over.
fn nearest(rows: &[TreeRow<&Entry>], mut indexes: impl Iterator<Item = usize>) -> Option<usize> {
    indexes.find(|index| entry_at(rows, *index).is_some())
}

/// The row of the folder the entry at `index` is in.
fn parent(rows: &[TreeRow<&Entry>], index: usize) -> Option<usize> {
    let (_, depth) = entry_at(rows, index)?;
    (0..index)
        .rev()
        .find(|above| entry_at(rows, *above).is_some_and(|(_, above)| above < depth))
}

impl Explorer {
    pub(super) fn key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if focus_by_tab(event, window, cx) {
            return cx.stop_propagation();
        }
        if event.keystroke.modifiers.modified() || self.closing(cx) {
            return;
        }
        if let Some(step) = Step::for_key(&event.keystroke.key) {
            cx.stop_propagation();
            self.step(step, cx);
        }
    }

    /// Tab reached the tree: the row the keys start from comes into view.
    pub(super) fn reveal_by_tab(
        &mut self,
        _: &RevealFocused,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The areas around the tree answer it too.
        cx.propagate();
        self.reveal_cursor = true;
        cx.notify();
    }

    pub(super) fn step(&mut self, step: Step, cx: &mut Context<Self>) {
        let rows = self.rows(cx);
        let act = self
            .cursor_row(&rows, cx)
            .and_then(|at| act(&rows, at, step, self.folder_state(&rows, at, cx)));
        match act {
            Some(Act::MoveTo(index)) => {
                self.cursor = entry_at(&rows, index).map(|(entry, _)| entry.relative_path.clone());
                self.reveal_cursor = true;
                cx.notify();
            }
            Some(Act::Open(entry)) => {
                self.cursor = Some(entry.relative_path.clone());
                self.open_entry(&entry, cx);
            }
            None => {}
        }
    }

    /// Where the keyboard is: the row last moved to, else the open file's, else the first.
    pub(super) fn cursor_row(&self, rows: &[TreeRow<&Entry>], cx: &App) -> Option<usize> {
        let row_of = |path: &PathBuf| {
            (0..rows.len()).find(|index| {
                entry_at(rows, *index).is_some_and(|(entry, _)| entry.relative_path == *path)
            })
        };
        let wanted = [
            self.cursor.as_ref(),
            self.settings(cx).selected_file.as_ref(),
        ];
        wanted
            .into_iter()
            .flatten()
            .find_map(row_of)
            .or_else(|| nearest(rows, 0..rows.len()))
    }

    /// Whether the folder at `index` is open; `None` for a file.
    fn folder_state(
        &self,
        rows: &[TreeRow<&Entry>],
        index: usize,
        cx: &App,
    ) -> Option<FolderState> {
        let (entry, _) = entry_at(rows, index).filter(|(entry, _)| entry.is_dir)?;
        Some(if self.is_expanded(&entry.relative_path, cx) {
            FolderState::Open
        } else {
            FolderState::Closed
        })
    }
}

/// What `step` does from the row at `at`, whose folder, if it is one, is as `folder` says.
fn act(
    rows: &[TreeRow<&Entry>],
    at: usize,
    step: Step,
    folder: Option<FolderState>,
) -> Option<Act> {
    let (entry, _) = entry_at(rows, at)?;
    let target = match (step, folder) {
        (Step::Open, _)
        | (Step::Inward, Some(FolderState::Closed))
        | (Step::Outward, Some(FolderState::Open)) => return Some(Act::Open(entry.clone())),
        (Step::Inward, _) => {
            nearest(rows, (at + 1)..rows.len()).filter(|inner| parent(rows, *inner) == Some(at))
        }
        (Step::Outward, _) => parent(rows, at),
        (Step::Previous, _) => nearest(rows, (0..at).rev()),
        (Step::Next, _) => nearest(rows, (at + 1)..rows.len()),
        (Step::First, _) => nearest(rows, 0..rows.len()),
        (Step::Last, _) => nearest(rows, (0..rows.len()).rev()),
    };
    target.map(Act::MoveTo)
}
