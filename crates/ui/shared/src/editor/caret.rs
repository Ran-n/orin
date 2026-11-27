// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:41.054648
//+ Revised: 	2026/11/25 19:51:06.168629
// -----------------------------------------------------------------------------

//! Where the caret is: text offsets against drawn rows, and scrolling to keep it in view.

use super::{
    CaretEnd, TextEditor, Vertical, WrapSide,
    motion::Goal,
    paint::{EditorLine, Geometry, Gutter},
};
use gpui::{Bounds, Pixels, Point, point, px, size};
use std::ops::Range;

/// The middle of a row, so rounding never picks its neighbour.
const ROW_MIDDLE: f32 = 0.5;

/// A place in the text as drawn: its offset and the drawn row it is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub offset: usize,
    pub row: usize,
}

impl TextEditor {
    pub fn offset_at(&self, point: Point<Pixels>) -> usize {
        self.place_at(point).offset
    }

    /// The text offset under `point` and the drawn row it is on.
    pub fn place_at(&self, point: Point<Pixels>) -> Place {
        let end = self.buffer().text().len();
        let Some(bounds) = self.bounds else {
            return Place {
                offset: end,
                row: 0,
            };
        };
        let geometry = self.geometry();
        let row =
            ((f32::from(point.y - bounds.top()) - geometry.top) / geometry.line).max(0.) as usize;
        let x = (point.x - bounds.left() - px(geometry.left)).max(px(0.));
        Place {
            offset: self.offset_at_row(row, x).unwrap_or(end),
            row,
        }
    }

    /// The end of the selection that moves: where the caret is.
    pub fn caret(&self) -> usize {
        let selection = self.buffer().selection();
        match self.caret_end {
            CaretEnd::Start => selection.start,
            CaretEnd::End => selection.end,
        }
    }

    /// The line of text holding `cursor`, and `cursor` as an index into it.
    pub(super) fn line_at(&self, cursor: usize) -> Option<(&EditorLine, usize)> {
        let entry = self.lines.iter().rfind(|entry| entry.offset <= cursor)?;
        Some((entry, (cursor - entry.offset).min(entry.len)))
    }

    /// The line drawn on row `row`; `None` below the last row.
    fn line_on_row(&self, row: usize) -> Option<&EditorLine> {
        self.lines.iter().find(|entry| row < entry.row + entry.rows)
    }

    /// The drawn row of a wrapped prompt that `cursor` is on, and that row's text range.
    /// `None` when the text isn't wrapped (a file, or before the first layout).
    pub fn drawn_row(&self, cursor: usize) -> Option<(usize, Range<usize>)> {
        let (entry, index) = self.line_at(cursor)?;
        let (row, _) = entry.caret_place(index, self.wrap_side)?;
        let range = entry.row_ranges().swap_remove(row);
        Some((
            entry.row + row,
            entry.offset + range.start..entry.offset + range.end,
        ))
    }

    /// The side a caret sent to `place` is drawn on: [`WrapSide::RowStart`] when it is where its
    /// drawn row starts after a wrap, the one place a caret could also be drawn at the end of the
    /// row above.
    pub fn wrap_side_at(&self, place: Place) -> WrapSide {
        let Place { offset, row } = place;
        let starts_row = self
            .line_on_row(row)
            .filter(|entry| row > entry.row && entry.wrapped.is_some())
            .is_some_and(|entry| {
                let range = entry.row_ranges().swap_remove(row - entry.row);
                entry.offset + range.start == offset
            });
        if starts_row {
            WrapSide::RowStart
        } else {
            WrapSide::RowEnd
        }
    }

    /// The text offset closest to `x` on drawn row `row`; `None` below the last row.
    pub fn offset_at_row(&self, row: usize, x: Pixels) -> Option<usize> {
        let entry = self.line_on_row(row)?;
        if let Some(wrapped) = &entry.wrapped {
            let line_height = px(Geometry::current(Gutter::Hidden).line);
            let within = point(x, line_height * ((row - entry.row) as f32 + ROW_MIDDLE));
            let (Ok(index) | Err(index)) = wrapped.closest_index_for_position(within, line_height);
            return Some(entry.offset + index);
        }
        Some(match &entry.shaped {
            Some(shaped) => entry.offset + shaped.closest_index_for_x(x).min(entry.shown()),
            // A drag past the edge of the window: off-screen lines aren't shaped, so the
            // selection reaches the start or end of that line.
            None if x == px(0.) => entry.offset,
            None => entry.offset + entry.len,
        })
    }

    /// One drawn row up or down from `cursor`, keeping its horizontal place, in a wrapped
    /// prompt: the offset there and the row. `None` when the text isn't wrapped (a file, or
    /// before the first layout) or there is no row that way.
    pub fn row_above_or_below(&self, cursor: usize, way: Vertical) -> Option<Place> {
        self.row_towards(cursor, way).map(|(place, _)| place)
    }

    /// [`Self::row_above_or_below`], with the horizontal place it kept: the one the run of
    /// vertical moves began at, so crossing a short row doesn't lose it.
    pub(super) fn row_towards(&self, cursor: usize, way: Vertical) -> Option<(Place, Pixels)> {
        let (entry, index) = self.line_at(cursor)?;
        let (row, x) = entry.caret_place(index, self.wrap_side)?;
        let x = match self.goal {
            Some(Goal::X(goal)) => goal,
            _ => x,
        };
        let row = entry.row + row;
        let target = match way {
            Vertical::Down => row + 1,
            Vertical::Up => row.checked_sub(1)?,
        };
        let place = Place {
            offset: self.offset_at_row(target, x)?,
            row: target,
        };
        Some((place, x))
    }

    /// Where the caret at `cursor` is drawn in a canvas at `bounds`; on a file's off-screen line,
    /// which isn't shaped, at its left edge. `None` before the first layout.
    pub(super) fn caret_bounds(
        &self,
        cursor: usize,
        bounds: Bounds<Pixels>,
    ) -> Option<Bounds<Pixels>> {
        let (entry, index) = self.line_at(cursor)?;
        let (row, x) = entry
            .caret_place(index, self.wrap_side)
            .unwrap_or_else(|| (0, entry.file_x(index).unwrap_or_default()));
        let geometry = self.geometry();
        let top = geometry.top + (entry.row + row) as f32 * geometry.line;
        let corner = point(px(geometry.left) + x, px(top));
        Some(Bounds::new(
            bounds.origin + corner,
            size(px(0.), px(geometry.line)),
        ))
    }
}
