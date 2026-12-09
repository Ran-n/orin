// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:41.194504
//+ Revised: 	2026/11/30 05:42:00.621999
// -----------------------------------------------------------------------------

//! The second pass of a frame: draw the lines, the selection, line numbers and the caret.

use super::{
    EditorLine, Geometry, Gutter, PlacedLine, RowPlace,
    band::{RowSpan, band},
    labels,
    marks::Marks,
    paint_caret,
    wrapped::PlacedPrompt,
};
use crate::{
    editor::{TextEditor, WrapSide},
    theme,
};
use gpui::{App, Bounds, Pixels, Point, Window, fill, point, px, rgba};
use std::ops::Range;

/// What every line of one frame is drawn with.
pub(super) struct Painter<'a> {
    pub(super) bounds: Bounds<Pixels>,
    pub(super) geometry: Geometry,
    pub(super) selection: Range<usize>,
    /// Whether the caret is drawn: the editor has the keyboard and nothing is selected.
    pub(super) caret: bool,
    /// Which row the caret at a wrap point is drawn on.
    pub(super) wrap_side: WrapSide,
    gutter: Gutter,
    marks: Marks<'a>,
}

/// A laid-out line and its number, counting from 1.
struct NumberedLine<'a> {
    number: usize,
    entry: &'a EditorLine,
}

pub(super) fn paint_lines(
    view: &mut TextEditor,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    let painter = Painter::of(view, bounds, window);
    for (index, entry) in view.lines.iter().enumerate() {
        let line = NumberedLine {
            number: index + 1,
            entry,
        };
        painter.line(&line, window, cx);
    }
    if painter.gutter == Gutter::Hidden && view.buffer().text().is_empty() {
        painter.placeholder(view.placeholder, window, cx);
    } else {
        painter.ghost(view, window, cx);
    }
}

impl<'a> Painter<'a> {
    /// The painter for this frame, read from the editor before anything is painted.
    fn of(view: &'a TextEditor, bounds: Bounds<Pixels>, window: &Window) -> Self {
        let selection = view.buffer().selection();
        Self {
            bounds,
            geometry: view.geometry(),
            caret: selection.is_empty() && view.focus.is_focused(window),
            selection,
            wrap_side: view.wrap_side,
            gutter: view.gutter(),
            marks: Marks::of(view),
        }
    }

    /// The placeholder of an empty prompt, drawn on its first row.
    fn placeholder(&self, text: &'static str, window: &mut Window, cx: &mut App) {
        let place = RowPlace {
            origin: self.origin(0),
            height: self.line_height(),
        };
        labels::paint_placeholder(text, place, window, cx);
    }

    pub(super) fn line_height(&self) -> Pixels {
        px(self.geometry.line)
    }

    /// Where the text of drawn row `row` starts.
    pub(super) fn origin(&self, row: usize) -> Point<Pixels> {
        let top = self.geometry.top + row as f32 * self.geometry.line;
        point(
            self.bounds.left() + px(self.geometry.left),
            self.bounds.top() + px(top),
        )
    }

    fn line(&self, numbered: &NumberedLine, window: &mut Window, cx: &mut App) {
        let entry = numbered.entry;
        let origin = self.origin(entry.row);
        let bottom = origin.y + self.line_height() * (entry.rows as f32);
        if bottom < px(0.) || origin.y > window.viewport_size().height {
            return;
        }
        if let Some(wrapped) = &entry.wrapped {
            let placed = PlacedPrompt {
                entry,
                wrapped,
                origin,
            };
            self.wrapped_line(&placed, window, cx);
        } else if let Some(line) = &entry.shaped {
            let placed = PlacedLine {
                number: numbered.number,
                entry,
                line,
                origin,
            };
            self.file_line(&placed, window, cx);
        }
    }

    fn file_line(&self, placed: &PlacedLine, window: &mut Window, cx: &mut App) {
        let frame = (self.line_height(), self.bounds);
        self.marks.paint(placed, frame, window);
        self.file_selection(placed, window);
        if let Err(error) = placed
            .line
            .paint(placed.origin, self.line_height(), window, cx)
        {
            tracing::warn!(%error, "Editor line could not be painted");
        }
        if self.gutter == Gutter::LineNumbers {
            self.line_number(placed, window, cx);
        }
        self.file_caret(placed, window);
    }

    /// The line's number in the gutter, beside its first row.
    fn line_number(&self, placed: &PlacedLine, window: &mut Window, cx: &mut App) {
        let left = self.bounds.left() + px(self.geometry.number_left);
        let place = RowPlace {
            origin: point(left, placed.origin.y),
            height: self.line_height(),
        };
        labels::paint_number(placed.number, place, window, cx);
    }

    /// The caret, when it sits on this file line.
    fn file_caret(&self, placed: &PlacedLine, window: &mut Window) {
        let (entry, origin) = (placed.entry, placed.origin);
        let end = self.selection.end;
        if !self.caret || !(entry.offset..=entry.offset + entry.len).contains(&end) {
            return;
        }
        if let Some(x) = entry.file_x(end - entry.offset) {
            paint_caret(point(origin.x + x, origin.y), window);
        }
    }

    /// The part of the selection on this line, kept inside the editor's right edge.
    fn file_selection(&self, placed: &PlacedLine, window: &mut Window) {
        let (entry, line, origin) = (placed.entry, placed.line, placed.origin);
        let row = RowSpan {
            bytes: entry.offset..entry.offset + entry.shown(),
            line_end: Some(entry.offset + entry.len),
        };
        let Some(band) = band(&self.selection, &row) else {
            return;
        };
        let left = origin.x + line.x_for_index(band.columns.start);
        let right = origin.x + line.x_for_index(band.columns.end) + band.break_width();
        self.paint_band(left..right.min(self.bounds.right()), origin.y, window);
    }

    /// The selection's band across one row, over `across`, its top edge at `top`.
    pub(super) fn paint_band(&self, across: Range<Pixels>, top: Pixels, window: &mut Window) {
        let band = Bounds::from_corners(
            point(across.start, top),
            point(across.end, top + self.line_height()),
        );
        window.paint_quad(fill(band, rgba(theme::colors().selection)));
    }
}
