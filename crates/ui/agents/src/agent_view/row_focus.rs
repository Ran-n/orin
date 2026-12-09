/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.768995
+ Revised: 	2026/12/02 16:35:20.768995
*/

//! The keyboard on the conversation's rows: **Go to the last message** rings the last reply,
//! message or tool line; Up and Down move the ring, Enter or Space opens or shuts a fold, Ctrl+C
//! (Cmd+C) copies the row's text, and Escape gives the keyboard back to the message box.
//!
//! One focus handle serves every row, made the first time it is needed: only the row ringed
//! tracks it, so a long conversation costs no handle per row.

use super::AgentView;
use crate::agent_layout::rows::Row;
use gpui::{App, ClipboardItem, Context, FocusHandle, KeyDownEvent, Window};

/// Which row has the keyboard, and the handle it tracks while it does.
#[derive(Default)]
pub struct RowFocus {
    handle: Option<FocusHandle>,
    index: usize,
}

/// What a key on a ringed row does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RowKey {
    Up,
    Down,
    Fold,
    Copy,
    Back,
}

/// The row key `event` presses, if any.
pub(crate) fn row_key(event: &KeyDownEvent) -> Option<RowKey> {
    let keys = &event.keystroke;
    let modifiers = keys.modifiers;
    let plain = !modifiers.modified();
    let copy = modifiers.secondary() && !modifiers.shift && !modifiers.alt;
    match keys.key.as_str() {
        "up" if plain => Some(RowKey::Up),
        "down" if plain => Some(RowKey::Down),
        "enter" | "space" if plain => Some(RowKey::Fold),
        "c" if copy => Some(RowKey::Copy),
        "escape" if plain => Some(RowKey::Back),
        _ => None,
    }
}

/// Whether the keyboard can stop on `row`: the note before anything is said and the changed
/// files under everything are no part of the exchange.
fn stops_on(row: &Row) -> bool {
    !matches!(row, Row::Empty | Row::Changed | Row::Day(_))
}

impl AgentView {
    /// The row with the keyboard, while one has it.
    pub fn ringed_row(&self, window: &Window) -> Option<usize> {
        let handle = self.row_focus.handle.as_ref()?;
        handle.is_focused(window).then_some(self.row_focus.index)
    }

    /// The handle the ringed row tracks, when `index` is that row.
    pub(crate) fn row_handle(&self, index: usize) -> Option<FocusHandle> {
        let handle = self.row_focus.handle.as_ref()?;
        (self.row_focus.index == index).then(|| handle.clone())
    }

    /// Ring the conversation's last reply, message or tool line, scrolled into view; `false`
    /// when there is none.
    pub fn focus_last_row(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(index) = self.rows.iter().rposition(stops_on) else {
            return false;
        };
        self.ring_row(index, window, cx);
        true
    }

    fn ring_row(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let handle = self
            .row_focus
            .handle
            .get_or_insert_with(|| cx.focus_handle())
            .clone();
        self.row_focus.index = index;
        self.list.scroll_to_reveal_item(index);
        window.focus(&handle);
        cx.notify();
    }

    /// Act on `key` pressed on the ringed row.
    pub(crate) fn press_row_key(
        &mut self,
        key: RowKey,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let index = self.row_focus.index;
        match key {
            RowKey::Up => {
                if let Some(above) = self.rows[..index.min(self.rows.len())]
                    .iter()
                    .rposition(stops_on)
                {
                    self.ring_row(above, window, cx);
                }
            }
            RowKey::Down => {
                let below = self.rows.iter().skip(index + 1).position(stops_on);
                if let Some(below) = below {
                    self.ring_row(index + 1 + below, window, cx);
                }
            }
            RowKey::Fold => {
                if let Some(id) = self.rows.get(index).and_then(|row| self.fold_id(row)) {
                    self.toggle_open(&id, cx);
                }
            }
            RowKey::Copy => {
                if let Some(text) = self.rows.get(index).and_then(|row| self.row_text(row, cx)) {
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                }
            }
            RowKey::Back => window.focus(&self.composer.read(cx).focus),
        }
    }

    /// The fold a row opens and shuts: a long message, reasoning, a call or a run of reads.
    fn fold_id(&self, row: &Row) -> Option<String> {
        let call = |at: usize| self.snapshot.tool_calls.get(at).map(|call| call.id.clone());
        match row {
            Row::User(index) => Some(format!("user-{index}")),
            Row::Thought(index) => Some(format!("thought-{index}")),
            Row::Tools { calls, .. } if calls.len() == 1 => {
                call(calls.start).map(|id| format!("call-{id}"))
            }
            Row::Tools { calls, .. } => call(calls.start).map(|id| format!("reads-{id}")),
            Row::Steps { turn, .. } => Some(crate::agent_layout::steps_line::steps_key(*turn)),
            _ => None,
        }
    }

    /// What Ctrl+C copies from a row: a reply's Markdown source, a message's text, a call's
    /// title.
    pub(crate) fn row_text(&self, row: &Row, _: &App) -> Option<String> {
        let message = |index: &usize| self.snapshot.messages.get(*index).map(|m| m.text.clone());
        match row {
            Row::User(index) | Row::Thought(index) | Row::Notice(index) | Row::Switch(index) => {
                message(index)
            }
            Row::Reply { message: index, .. } => message(index),
            Row::Tools { calls, .. } => {
                let titles: Vec<String> = self
                    .snapshot
                    .tool_calls
                    .get(calls.clone())?
                    .iter()
                    .map(|call| call.title.clone())
                    .collect();
                Some(titles.join("\n"))
            }
            Row::Empty | Row::Changed | Row::Steps { .. } | Row::Day(_) => None,
        }
    }
}
