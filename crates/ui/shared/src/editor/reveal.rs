// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:41.664135
//+ Revised: 	2026/11/25 19:51:06.732007
// -----------------------------------------------------------------------------

//! Scrolling the editor just far enough to keep the caret in view.

use super::TextEditor;
use gpui::{Pixels, Point, Size, px};

/// Room kept between the caret and the right edge of a file, so the next characters show.
const CARET_MARGIN: f32 = 24.0;

/// Where the caret is drawn, as far as the last layout knows.
struct CaretSpot {
    row: usize,
    /// Its distance from the text's left edge in a file whose line is shaped. A wrapped prompt
    /// never scrolls sideways.
    x: Option<Pixels>,
    /// A file's off-screen line isn't shaped: once scrolled to, it is, and the next layout
    /// finishes the sideways part.
    settled: bool,
}

impl TextEditor {
    /// Scroll just far enough to show the caret when it moved since it was last shown, as
    /// typing, arrow keys and dragging expect. `true` when the view scrolled and must be drawn
    /// again.
    pub fn reveal_caret(&mut self) -> bool {
        let caret = self.caret();
        let Some(viewport) = self.caret_viewport(caret) else {
            return false;
        };
        let Some(spot) = self.caret_spot(caret) else {
            return false;
        };
        let before = self.scroll.offset();
        let offset = self.offset_showing(&spot, before, viewport);
        if spot.settled || offset == before {
            self.shown_caret = Some(caret);
        }
        if offset == before {
            return false;
        }
        self.scroll.set_offset(offset);
        true
    }

    /// The viewport the caret must be brought into, or `None` when the caret was already shown or
    /// there is no layout yet.
    fn caret_viewport(&self, caret: usize) -> Option<Size<Pixels>> {
        let viewport = self.scroll.bounds().size;
        // Before the first layout there is no viewport to bring the caret into.
        if self.shown_caret == Some(caret) || viewport.height <= px(0.) {
            return None;
        }
        Some(viewport)
    }

    fn caret_spot(&self, caret: usize) -> Option<CaretSpot> {
        let (entry, index) = self.line_at(caret)?;
        let wrapped_row = entry.caret_place(index, self.wrap_side).map(|(row, _)| row);
        let x = match wrapped_row {
            Some(_) => None,
            None => entry.file_x(index),
        };
        Some(CaretSpot {
            row: entry.row + wrapped_row.unwrap_or(0),
            x,
            settled: x.is_some() || entry.wrapped.is_some(),
        })
    }

    /// The scroll offset nearest `before` that shows the caret's row and, in a file, its column.
    fn offset_showing(
        &self,
        spot: &CaretSpot,
        before: Point<Pixels>,
        viewport: Size<Pixels>,
    ) -> Point<Pixels> {
        let geometry = self.geometry();
        let mut offset = before;
        // The row with the padding above and below it, so the last row shows the box's end.
        let top = px(spot.row as f32 * geometry.line);
        let bottom = top + px(geometry.line + 2. * geometry.top);
        offset.y = reveal(offset.y, top, bottom, viewport.height);
        if let Some(x) = spot.x {
            // From the gutter's edge at the first column to a margin past the caret.
            let right = x + px(geometry.left + CARET_MARGIN);
            offset.x = reveal(offset.x, x, right, viewport.width);
        }
        offset
    }
}

/// The scroll offset (zero or negative) that shows `start..end` of the content in a viewport
/// `size` long, moving as little as possible from `offset`.
fn reveal(offset: Pixels, start: Pixels, end: Pixels, size: Pixels) -> Pixels {
    if start < -offset {
        -start
    } else if end > -offset + size {
        -(end - size)
    } else {
        offset
    }
}

#[cfg(test)]
mod tests {
    use super::reveal;
    use gpui::px;

    #[test]
    fn unit_reveal_scrolls_only_as_far_as_needed() {
        // A 100-long viewport showing 50..150 of the content.
        let offset = px(-50.);
        let shown = |start: f32, end: f32| reveal(offset, px(start), px(end), px(100.));
        assert_eq!(shown(60., 80.), offset, "in view");
        assert_eq!(shown(20., 40.), px(-20.), "above");
        assert_eq!(shown(160., 180.), px(-80.), "below");
        let at_start = reveal(px(0.), px(0.), px(20.), px(100.));
        assert_eq!(at_start, px(0.), "at the start");
    }
}
