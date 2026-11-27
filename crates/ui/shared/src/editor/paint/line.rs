// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:41.394140
//+ Revised: 	2026/11/25 19:51:07.336570
// -----------------------------------------------------------------------------

//! One laid-out line of the editor's text.

use crate::{editor::WrapSide, long_line::CUT_MARK};
use gpui::{Pixels, ShapedLine, WrappedLine};
use orin_syntax::MAX_LINE;
use std::ops::Range;

/// A line's drawn form: shaped while a file's line is on screen, wrapped for a prompt's line.
#[derive(Default)]
pub(super) struct LineForm {
    pub(super) shaped: Option<ShapedLine>,
    pub(super) wrapped: Option<WrappedLine>,
}

/// One line of the text: where it starts, its length without the line break, and its shaped
/// form when it was on screen at the last layout.
pub struct EditorLine {
    pub offset: usize,
    pub len: usize,
    /// A file's line, shaped while it is on screen. Files are never wrapped.
    pub shaped: Option<gpui::ShapedLine>,
    /// A prompt's line, wrapped to the width of its box.
    pub wrapped: Option<gpui::WrappedLine>,
    /// The drawn row this line starts on, counting wrapped rows above it.
    pub row: usize,
    /// How many drawn rows the line takes: one unless it wraps.
    pub rows: usize,
}

impl EditorLine {
    /// The drawn row just below this line.
    pub(super) fn next_row(&self) -> usize {
        self.row + self.rows
    }

    /// A line of `len` bytes at `offset` drawn from `row` in `form`. It takes one drawn row per
    /// wrapped row, or one when it isn't wrapped.
    pub(super) fn new(offset: usize, len: usize, row: usize, form: LineForm) -> Self {
        let LineForm { shaped, wrapped } = form;
        let rows = wrapped
            .as_ref()
            .map_or(1, |wrapped| wrapped.wrap_boundaries().len() + 1);
        Self {
            offset,
            len,
            shaped,
            wrapped,
            row,
            rows,
        }
    }

    /// How many of a file line's bytes are drawn: all of them, unless it is too long to be.
    pub fn shown(&self) -> usize {
        match &self.shaped {
            Some(shaped) if self.len > MAX_LINE => shaped.text.len() - CUT_MARK.len(),
            _ => self.len,
        }
    }

    /// How far from its left edge `index` of a file's line is drawn; past what is drawn of the
    /// line, where it is cut. `None` while the line is off screen.
    pub(in crate::editor) fn file_x(&self, index: usize) -> Option<Pixels> {
        let shaped = self.shaped.as_ref()?;
        Some(shaped.x_for_index(index.min(self.shown())))
    }

    /// The byte ranges of this line's drawn rows, relative to the line.
    pub fn row_ranges(&self) -> Vec<Range<usize>> {
        let mut start = 0;
        let mut ranges: Vec<_> = self
            .wrap_ends()
            .map(|end| {
                let range = start..end;
                start = end;
                range
            })
            .collect();
        ranges.push(start..self.len);
        ranges
    }

    /// Where each wrapped row of this line ends, as byte offsets; none for an unwrapped line, which
    /// is one row.
    fn wrap_ends(&self) -> impl Iterator<Item = usize> + '_ {
        self.wrapped.iter().flat_map(|wrapped| {
            wrapped.wrap_boundaries().iter().map(move |boundary| {
                wrapped.unwrapped_layout.runs[boundary.run_ix].glyphs[boundary.glyph_ix].index
            })
        })
    }

    /// Where the caret at `index` of a wrapped line is drawn: its row within the line and its
    /// distance from the row's left edge. `None` for a line that isn't wrapped (a file's).
    ///
    /// Where the line breaks, `index` ends one row and starts the next; `side` picks which row the
    /// caret is drawn on.
    pub fn caret_place(&self, index: usize, side: WrapSide) -> Option<(usize, Pixels)> {
        let layout = &self.wrapped.as_ref()?.unwrapped_layout;
        let ranges = self.row_ranges();
        let mut row = ranges.iter().position(|range| index <= range.end)?;
        if side == WrapSide::RowStart && index == ranges[row].end && row + 1 < ranges.len() {
            row += 1;
        }
        Some((
            row,
            layout.x_for_index(index) - layout.x_for_index(ranges[row].start),
        ))
    }
}
