// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:51.581087
//+ Revised: 	2026/11/25 19:51:07.393844
// -----------------------------------------------------------------------------

//! What a file's lines show beside the text and selection: a faint background on the caret's
//! line, the find bar's matches (the current one stronger), and a box around the bracket at the
//! caret and its partner.

use super::PlacedLine;
use crate::{editor::TextEditor, theme};
use gpui::{Bounds, Pixels, Point, ShapedLine, Window, fill, outline, point, rgba};
use orin_editor::matching_bracket;
use std::ops::Range;

/// `colors.hover` at about 40% for the caret's line.
const LINE_ALPHA: u32 = 0x66;
/// `colors.warning` behind find matches: faint for each, stronger for the current one.
const MATCH_ALPHA: u32 = 0x40;
const CURRENT_MATCH_ALPHA: u32 = 0x90;

/// The marks of one frame, taken from the editor before painting.
#[derive(Default)]
pub(super) struct Marks<'a> {
    /// The caret's line, as byte offsets, when the editor shows a file and nothing is selected.
    current_line: Option<Range<usize>>,
    /// In text order, so each row looks up its own.
    matches: &'a [Range<usize>],
    current_match: Option<usize>,
    brackets: Vec<usize>,
}

impl<'a> Marks<'a> {
    pub(super) fn of(view: &'a TextEditor) -> Self {
        if view.document().is_none() {
            return Self::default();
        }
        let text = view.buffer().text();
        let selection = view.buffer().selection();
        let caret = selection.end;
        let find = view.find.as_ref();
        Self {
            current_line: selection
                .is_empty()
                .then(|| orin_editor::line_start(text, caret)..orin_editor::line_end(text, caret)),
            matches: find.map_or(&[], |state| state.matches.as_slice()),
            current_match: find.and_then(|state| state.current),
            brackets: matching_bracket(text, caret).map_or_else(Vec::new, |(a, b)| vec![a, b]),
        }
    }

    /// Paint the marks that fall on `placed`, under its text.
    pub(super) fn paint(
        &self,
        placed: &PlacedLine,
        (height, editor): (Pixels, Bounds<Pixels>),
        window: &mut Window,
    ) {
        let row = MarkedRow {
            line: placed.line,
            span: placed.entry.offset..placed.entry.offset + placed.entry.shown(),
            origin: placed.origin,
            height,
        };
        if self
            .current_line
            .as_ref()
            .is_some_and(|current| current.start == placed.entry.offset)
        {
            self.paint_current_line(placed.origin, (height, editor), window);
        }
        self.paint_matches(&row, window);
        self.paint_brackets(&row, window);
    }

    /// The faint band behind the caret's line, across the editor's width.
    fn paint_current_line(
        &self,
        origin: Point<Pixels>,
        (height, editor): (Pixels, Bounds<Pixels>),
        window: &mut Window,
    ) {
        let colors = theme::colors();
        let band = Bounds::from_corners(
            point(editor.left(), origin.y),
            point(editor.right(), origin.y + height),
        );
        window.paint_quad(fill(band, rgba((colors.hover << 8) | LINE_ALPHA)));
    }

    /// The find matches that fall on the row, the current one stronger.
    fn paint_matches(&self, row: &MarkedRow, window: &mut Window) {
        let colors = theme::colors();
        let first = first_reaching(self.matches, row.span.start);
        for (index, found) in self.matches.iter().enumerate().skip(first) {
            if found.start > row.span.end {
                break;
            }
            if overlaps(found, &row.span) {
                let color = rgba((colors.warning << 8) | self.match_alpha(index));
                window.paint_quad(fill(row.area(found), color));
            }
        }
    }

    /// The alpha of match `index`: the current match is stronger than the others.
    fn match_alpha(&self, index: usize) -> u32 {
        if Some(index) == self.current_match {
            CURRENT_MATCH_ALPHA
        } else {
            MATCH_ALPHA
        }
    }

    /// The boxes around the bracket pair's brackets that fall on the row.
    fn paint_brackets(&self, row: &MarkedRow, window: &mut Window) {
        let colors = theme::colors();
        for bracket in self.brackets.iter().filter(|at| row.span.contains(at)) {
            window.paint_quad(outline(
                row.area(&(*bracket..bracket + 1)),
                rgba((colors.muted << 8) | 0xff),
                gpui::BorderStyle::Solid,
            ));
        }
    }
}

/// The first of `matches` that ends at or after `offset`: the ones before it are drawn above.
fn first_reaching(matches: &[Range<usize>], offset: usize) -> usize {
    matches.partition_point(|found| found.end < offset)
}

fn overlaps(range: &Range<usize>, span: &Range<usize>) -> bool {
    range.start < span.end && range.end > span.start
        || (range.start == span.start && range.is_empty())
}

/// A file line's row as the marks see it: its text, the bytes it covers, its top-left corner and
/// its height.
struct MarkedRow<'a> {
    line: &'a ShapedLine,
    span: Range<usize>,
    origin: Point<Pixels>,
    height: Pixels,
}

impl MarkedRow<'_> {
    /// Where `range` is drawn on this row, clipped to it.
    fn area(&self, range: &Range<usize>) -> Bounds<Pixels> {
        let (span, origin) = (&self.span, self.origin);
        let start = range.start.clamp(span.start, span.end) - span.start;
        let end = range.end.clamp(span.start, span.end) - span.start;
        Bounds::from_corners(
            point(origin.x + self.line.x_for_index(start), origin.y),
            point(
                origin.x + self.line.x_for_index(end),
                origin.y + self.height,
            ),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{first_reaching, overlaps};
    use std::ops::Range;

    #[test]
    fn unit_looking_up_a_row_finds_the_matches_a_scan_would() {
        let matches: Vec<Range<usize>> = (0..40).map(|at| at * 5..at * 5 + 3).collect();
        for span in [0..0, 0..7, 8..8, 3..5, 11..64, 190..198, 198..400, 300..310] {
            let scanned: Vec<_> = matches.iter().filter(|m| overlaps(m, &span)).collect();
            let found: Vec<_> = matches[first_reaching(&matches, span.start)..]
                .iter()
                .take_while(|found| found.start <= span.end)
                .filter(|found| overlaps(found, &span))
                .collect();
            assert_eq!(found, scanned, "{span:?}");
        }
    }
}
