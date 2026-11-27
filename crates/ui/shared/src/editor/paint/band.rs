// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 16:35:06.136220
//+ Revised: 	2026/11/25 19:51:07.170497
// -----------------------------------------------------------------------------

//! Which part of a drawn row the selection covers. The line break after a row counts as a
//! character: a blank line in the selection would otherwise show nothing.

use crate::{editor::measure::CHARACTER_WIDTH, theme};
use gpui::{Pixels, px};
use std::ops::Range;

/// A drawn row of text, as byte offsets into it.
pub(super) struct RowSpan {
    pub(super) bytes: Range<usize>,
    /// Where the line ends, on the last of its rows: what follows is its line break.
    pub(super) line_end: Option<usize>,
}

/// The part of a row that is selected.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Band {
    /// The row's bytes that are, counted from its start.
    pub(super) columns: Range<usize>,
    line_break: bool,
}

impl Band {
    /// What the line break adds to the band's width: about a character.
    pub(super) fn break_width(&self) -> Pixels {
        if self.line_break {
            theme::scaled(CHARACTER_WIDTH)
        } else {
            px(0.)
        }
    }
}

/// The part of `row` that `selection` covers; `None` when it covers none.
pub(super) fn band(selection: &Range<usize>, row: &RowSpan) -> Option<Band> {
    let within = |offset: usize| offset.clamp(row.bytes.start, row.bytes.end) - row.bytes.start;
    let columns = within(selection.start)..within(selection.end);
    let line_break = row
        .line_end
        .is_some_and(|end| selection.start <= end && end < selection.end);
    (line_break || !columns.is_empty()).then_some(Band {
        columns,
        line_break,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The band of a whole line `bytes`.
    fn line(selection: Range<usize>, bytes: Range<usize>) -> Option<Band> {
        let line_end = Some(bytes.end);
        band(&selection, &RowSpan { bytes, line_end })
    }

    #[test]
    fn regression_a_selected_blank_line_has_a_band() {
        // It was drawn with no width, and the caret is hidden while text is selected.
        let blank = line(3..4, 3..3).expect("a band");
        assert!(blank.break_width() > px(0.));
        assert_eq!(blank.columns, 0..0);
    }

    #[test]
    fn unit_a_line_break_is_part_of_the_band_only_when_selected() {
        let whole = line(0..6, 2..5).unwrap();
        assert_eq!((whole.columns.clone(), whole.line_break), (0..3, true));
        let text = line(2..5, 2..5).unwrap();
        assert_eq!((text.columns.clone(), text.line_break), (0..3, false));
        assert_eq!(text.break_width(), px(0.));
        let only_the_break = line(5..6, 2..5).unwrap();
        assert!(only_the_break.columns.is_empty() && only_the_break.line_break);
    }

    #[test]
    fn unit_a_row_the_selection_misses_has_no_band() {
        for selection in [0..2, 6..9, 5..5, 2..2, 3..3] {
            assert_eq!(line(selection.clone(), 2..5), None, "{selection:?}");
        }
    }

    #[test]
    fn unit_a_row_that_wraps_on_has_no_line_break() {
        let row = RowSpan {
            bytes: 2..5,
            line_end: None,
        };
        let band = band(&(0..9), &row).unwrap();
        assert_eq!((band.columns.clone(), band.line_break), (0..3, false));
    }

    #[test]
    fn unit_a_line_cut_short_ends_where_its_text_does() {
        let cut = RowSpan {
            bytes: 2..5,
            line_end: Some(50),
        };
        assert_eq!(band(&(10..20), &cut), None, "past what is drawn");
        assert!(band(&(10..51), &cut).unwrap().line_break);
    }
}
