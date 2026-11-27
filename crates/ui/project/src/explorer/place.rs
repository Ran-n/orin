// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:46.902650
//+ Revised: 	2026/11/24 11:25:46.902650
// -----------------------------------------------------------------------------

//! Where the tree is scrolled: remembered as it moves, and put back when the folder opens again.
//!
//! Doesn't own: keeping the place while the tree is read again (`tree_list.rs`).

use super::{Explorer, LOADING, TreeRow};
use crate::shared::SharedAccess;
use gpui::{App, Context, ListOffset, px};
use orin_project::Entry;

/// Whether the place of the last run is still to be put back.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Restoring {
    /// Until every open folder has been read, since the rows above the place aren't all there.
    #[default]
    Awaited,
    Done,
}

/// Whether a folder in the tree is still being read.
fn reading(rows: &[TreeRow<&Entry>]) -> bool {
    rows.iter()
        .any(|row| matches!(row, TreeRow::EntryNote(note, _) if *note == LOADING))
}

impl Explorer {
    /// Put the tree back at the row it was last shown from, or its last row when there are fewer.
    /// A tree scrolled meanwhile stays where it is.
    pub(super) fn restore_place(&mut self, rows: &[TreeRow<&Entry>], cx: &App) {
        if self.restoring == Restoring::Done || rows.is_empty() {
            return;
        }
        let top = self.list.state.logical_scroll_top();
        let moved = top.item_ix > 0 || top.offset_in_item > px(0.);
        if reading(rows) && !moved {
            return;
        }
        self.restoring = Restoring::Done;
        if !moved {
            self.list.state.scroll_to(ListOffset {
                item_ix: self.settings(cx).tree_row.min(rows.len() - 1),
                offset_in_item: px(0.),
            });
        }
    }

    /// Remember the row at the top, once this drawing is over: what is noted while drawing isn't
    /// observed.
    pub(super) fn remember_place(&self, cx: &mut Context<Self>) {
        if self.restoring == Restoring::Awaited || self.list.rows.is_empty() {
            return;
        }
        let top = self.list.state.logical_scroll_top().item_ix;
        let row = top.min(self.list.rows.len() - 1);
        if row == self.settings(cx).tree_row {
            return;
        }
        let shared = self.shared.clone();
        cx.defer(move |cx| {
            shared.update(cx, |shared, cx| {
                shared.edit(cx, |settings| settings.tree_row = row)
            })
        });
    }
}
