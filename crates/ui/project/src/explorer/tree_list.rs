// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 19:20:56.921204
//+ Revised: 	2026/11/24 07:48:54.819876
// -----------------------------------------------------------------------------

//! The tree's rows as a virtual list: only the rows on screen are drawn, whatever the tree holds,
//! and it keeps its place while the tree is read again.
//!
//! The rows aren't all one height (a note wraps), so this is GPUI's variable-height list. Doesn't
//! own: which rows there are (`explorer.rs`) or how one is drawn (`row.rs`).

use crate::theme;
use gpui::{AnyElement, App, ListAlignment, ListOffset, ListState, Window, list, prelude::*, px};
use orin_project::Entry;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    rc::Rc,
};

/// How far beyond the visible rows heights are measured, so scrolling doesn't show gaps.
const OVERDRAW: f32 = 600.0;

/// One row of the tree, with its depth where it is set in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum TreeRow<E> {
    Entry(E, usize),
    /// Why an open folder shows nothing, or not everything.
    Note(&'static str),
    /// [`TreeRow::Note`] as short as an entry, set in like the folder's entries would be.
    EntryNote(&'static str, usize),
}

impl<E> TreeRow<E> {
    fn as_ref(&self) -> TreeRow<&E> {
        match self {
            Self::Entry(entry, depth) => TreeRow::Entry(entry, *depth),
            Self::Note(text) => TreeRow::Note(text),
            Self::EntryNote(text, depth) => TreeRow::EntryNote(text, *depth),
        }
    }
}

impl TreeRow<&Entry> {
    fn cloned(self) -> TreeRow<Entry> {
        match self {
            Self::Entry(entry, depth) => TreeRow::Entry(entry.clone(), depth),
            Self::Note(text) => TreeRow::Note(text),
            Self::EntryNote(text, depth) => TreeRow::EntryNote(text, depth),
        }
    }
}

impl TreeRow<Entry> {
    fn path(&self) -> Option<&PathBuf> {
        match self {
            Self::Entry(entry, _) => Some(&entry.relative_path),
            _ => None,
        }
    }
}

pub(super) struct TreeList {
    pub(super) state: ListState,
    pub(super) rows: Rc<[TreeRow<Entry>]>,
    /// The text scale the rows were measured at, as the height of an entry's row.
    row_height: f32,
}

impl Default for TreeList {
    fn default() -> Self {
        Self {
            state: ListState::new(0, ListAlignment::Top, px(OVERDRAW)),
            rows: Rc::default(),
            row_height: 0.0,
        }
    }
}

impl TreeList {
    /// Show `rows`: the rows still there keep their place on screen.
    pub(super) fn follow(&mut self, rows: &[TreeRow<&Entry>]) {
        let row_height = theme::metric(theme::ROW_HEIGHT);
        let same = rows.len() == self.rows.len() && common(rows, &self.rows) == rows.len();
        if same && row_height == self.row_height {
            return;
        }
        let shown: Rc<[_]> = rows.iter().map(|row| row.cloned()).collect();
        let top = self.top_in(&shown);
        if row_height == self.row_height {
            self.splice(rows);
        } else {
            self.state.reset(rows.len());
        }
        self.row_height = row_height;
        self.rows = shown;
        // After every splice, which moves the top row along in its own way.
        self.state.scroll_to(top);
    }

    /// Replace only the rows that changed: the others keep their measured heights.
    fn splice(&self, rows: &[TreeRow<&Entry>]) {
        let kept = common(rows, &self.rows);
        let after = rows[kept..]
            .iter()
            .rev()
            .zip(self.rows[kept..].iter().rev())
            .take_while(|(new, old)| **new == old.as_ref())
            .count();
        self.state
            .splice(kept..self.rows.len() - after, rows.len() - after - kept);
    }

    /// Where the row at the top of the screen is in `rows`, or the first below it still there. A
    /// tree scrolled to its start stays there.
    fn top_in(&self, rows: &[TreeRow<Entry>]) -> ListOffset {
        let top = self.state.logical_scroll_top();
        let start = ListOffset {
            item_ix: 0,
            offset_in_item: px(0.),
        };
        if top.item_ix == 0 && top.offset_in_item == px(0.) {
            return start;
        }
        let places: HashMap<&Path, usize> = rows
            .iter()
            .enumerate()
            .filter_map(|(index, row)| Some((row.path()?.as_path(), index)))
            .collect();
        let shown = self.rows.iter().enumerate().skip(top.item_ix);
        let mut kept =
            shown.filter_map(|(old, row)| Some((old, *places.get(row.path()?.as_path())?)));
        match kept.next() {
            Some((old, new)) if old == top.item_ix => ListOffset {
                item_ix: new,
                ..top
            },
            Some((_, new)) => ListOffset {
                item_ix: new,
                ..start
            },
            // Nothing from the top row on is left: the end of what is.
            None => ListOffset {
                item_ix: rows.len(),
                ..start
            },
        }
    }

    /// Scroll as little as brings the row at `index` fully on screen.
    pub(super) fn reveal(&self, index: usize) {
        let screen = self.state.viewport_bounds();
        let row = self.state.bounds_for_item(index);
        if row.is_some_and(|row| row.top() >= screen.top() && row.bottom() <= screen.bottom()) {
            return;
        }
        // GPUI counts a row not measured yet as no height at all, so it only knows where a row is
        // when everything between it and the screen is measured: above it, and within the overdraw.
        let above = index <= self.state.logical_scroll_top().item_ix;
        if above || row.is_some_and(|row| row.top() < screen.bottom() + px(OVERDRAW)) {
            self.state.scroll_to_reveal_item(index);
        } else {
            self.state.scroll_to(ListOffset {
                item_ix: index,
                offset_in_item: px(0.),
            });
        }
    }

    /// The list, whose rows `draw` draws by index; the space above and below the tree scrolls with
    /// it.
    pub(super) fn element(
        &self,
        draw: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> AnyElement {
        let last = self.rows.len().saturating_sub(1);
        list(self.state.clone(), move |index, window, cx| {
            gpui::div()
                .when(index == 0, |row| row.pt_1())
                .when(index == last, |row| row.pb_1())
                .child(draw(index, window, cx))
                .into_any_element()
        })
        .flex_1()
        .into_any_element()
    }
}

/// How many rows at the start are the same.
fn common(rows: &[TreeRow<&Entry>], shown: &[TreeRow<Entry>]) -> usize {
    rows.iter()
        .zip(shown)
        .take_while(|(new, old)| **new == old.as_ref())
        .count()
}
