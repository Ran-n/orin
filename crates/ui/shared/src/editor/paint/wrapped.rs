// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:41.596221
//+ Revised: 	2026/11/30 05:42:00.760655
// -----------------------------------------------------------------------------

//! Wrapping and drawing a prompt's lines, which break at the width of their box.

use super::{
    EditorLine, RowPlace,
    band::{Band, RowSpan, band},
    draw::Painter,
    labels, paint_caret,
};
use crate::{
    editor::{TextEditor, WrapSide},
    theme,
};
use gpui::{App, Pixels, Point, TextAlign, TextRun, Window, WrappedLine, point};
use std::ops::Range;

/// `line` wrapped to `width`. A line that can't be shaped is logged and left undrawn rather
/// than taking the editor down.
pub(super) fn wrap_line(
    line: &str,
    runs: &[TextRun],
    width: Pixels,
    window: &mut Window,
) -> Option<WrappedLine> {
    window
        .text_system()
        .shape_text(
            line.to_owned().into(),
            theme::scaled(theme::CODE_TEXT),
            runs,
            Some(width),
            None,
        )
        .inspect_err(|error| tracing::warn!(%error, "Prompt line could not be wrapped"))
        .ok()?
        .into_iter()
        .next()
}

/// A prompt line as one frame draws it: the laid-out line, its wrapped text, and the top-left
/// corner of its first row.
#[derive(Clone, Copy)]
pub(super) struct PlacedPrompt<'a> {
    pub(super) entry: &'a EditorLine,
    pub(super) wrapped: &'a WrappedLine,
    pub(super) origin: Point<Pixels>,
}

impl Painter<'_> {
    /// One wrapped prompt line: its selection row by row, its text, and the caret when it is here.
    pub(super) fn wrapped_line(&self, placed: &PlacedPrompt, window: &mut Window, cx: &mut App) {
        self.wrapped_selection(placed, window);
        self.paint_wrapped(placed, window, cx);
        self.wrapped_caret(placed.entry, placed.origin, window);
    }

    /// The prompt line's text, drawn from its origin; a line that can't be painted is logged.
    fn paint_wrapped(&self, placed: &PlacedPrompt, window: &mut Window, cx: &mut App) {
        let painted = placed.wrapped.paint(
            placed.origin,
            self.line_height(),
            TextAlign::Left,
            None,
            window,
            cx,
        );
        if let Err(error) = painted {
            tracing::warn!(%error, "Prompt line could not be painted");
        }
    }

    fn wrapped_selection(&self, placed: &PlacedPrompt, window: &mut Window) {
        let layout = &placed.wrapped.unwrapped_layout;
        for (row, range) in placed.entry.row_ranges().into_iter().enumerate() {
            let Some(band) = self.selected_in_row(placed.entry, &range) else {
                continue;
            };
            let top = placed.origin.y + self.line_height() * row as f32;
            let x = |column: usize| layout.x_for_index(range.start + column);
            let left = placed.origin.x - x(0);
            let from = left + x(band.columns.start);
            let to = left + x(band.columns.end) + band.break_width();
            self.paint_band(from..to, top, window);
        }
    }

    /// The part of `range`, a row of `entry`, that the selection covers; `None` when it covers none.
    fn selected_in_row(&self, entry: &EditorLine, range: &Range<usize>) -> Option<Band> {
        let row = RowSpan {
            bytes: entry.offset + range.start..entry.offset + range.end,
            line_end: (range.end == entry.len).then_some(entry.offset + entry.len),
        };
        band(&self.selection, &row)
    }

    fn wrapped_caret(&self, entry: &EditorLine, origin: Point<Pixels>, window: &mut Window) {
        let caret = self.selection.end;
        if !self.caret || !(entry.offset..=entry.offset + entry.len).contains(&caret) {
            return;
        }
        if let Some((row, x)) = entry.caret_place(caret - entry.offset, self.wrap_side) {
            let top = origin.y + self.line_height() * row as f32;
            paint_caret(point(origin.x + x, top), window);
        }
    }
}

impl Painter<'_> {
    /// The prompt's ghost text, right after its last character while the caret is there.
    pub(super) fn ghost(&self, view: &TextEditor, window: &mut Window, cx: &mut App) {
        let Some(ghost) = view.ghost.as_deref() else {
            return;
        };
        let Some(last) = view.lines.last() else {
            return;
        };
        if self.selection.end != last.offset + last.len {
            return;
        }
        let Some((row, x)) = last.caret_place(last.len, WrapSide::RowEnd) else {
            return;
        };
        let origin = self.origin(last.row + row);
        let place = RowPlace {
            origin: point(origin.x + x, origin.y),
            height: self.line_height(),
        };
        labels::paint_placeholder(ghost, place, window, cx);
    }
}
