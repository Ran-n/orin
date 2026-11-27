// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:41.126110
//+ Revised: 	2026/11/25 19:51:06.507919
// -----------------------------------------------------------------------------

//! Caret movement over plain text: by character, and by line where the text isn't wrapped.

use super::Vertical;
use gpui::Pixels;
use orin_editor::{line_end, line_start};
use unicode_segmentation::UnicodeSegmentation;

/// The lines of `text` in order: where each starts, and its text as far as [`line_end`], which a
/// CR ends only in a CRLF.
pub(super) fn lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut next = 0;
    text.split('\n').map(move |raw| {
        let start = next;
        next = start + raw.len() + 1;
        let has_break = next <= text.len();
        let without_cr = raw.strip_suffix('\r').filter(|_| has_break);
        (start, without_cr.unwrap_or(raw))
    })
}

pub(super) fn previous(text: &str, cursor: usize) -> usize {
    text[..cursor]
        .grapheme_indices(true)
        .next_back()
        .map_or(0, |(index, _)| index)
}

pub(super) fn next(text: &str, cursor: usize) -> usize {
    text[cursor..]
        .grapheme_indices(true)
        .nth(1)
        .map_or(text.len(), |(index, _)| cursor + index)
}

/// Where a run of Up, Down and page moves is headed: it crosses shorter lines and returns to this
/// place on the first line long enough.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Goal {
    /// Graphemes from the start of a file's line.
    Column(usize),
    /// The distance from the left edge of a prompt's drawn rows.
    X(Pixels),
}

/// How many graphemes `cursor` is into its line.
pub(super) fn column_of(text: &str, cursor: usize) -> usize {
    text[line_start(text, cursor)..cursor]
        .graphemes(true)
        .count()
}

/// `column` one line up or down from `cursor`, or that line's end when it is shorter; `cursor`
/// when there is no line that way.
pub(super) fn vertical(text: &str, cursor: usize, way: Vertical, column: usize) -> usize {
    let start = line_start(text, cursor);
    let destination = match way {
        Vertical::Down => text[cursor..].find('\n').map(|index| cursor + index + 1),
        Vertical::Up => start.checked_sub(1).map(|above| line_start(text, above)),
    };
    let Some(start) = destination else {
        return cursor;
    };
    let end = line_end(text, start);
    start
        + text[start..end]
            .grapheme_indices(true)
            .nth(column)
            .map_or(end - start, |(index, _)| index)
}

#[cfg(test)]
mod tests {
    use super::lines;
    use orin_editor::line_end;

    proptest::proptest! {
        #[test]
        fn property_lines_end_where_the_model_says(text in "[a\r\né]{0,16}") {
            let mut count = 0;
            for (start, line) in lines(&text) {
                proptest::prop_assert_eq!(start + line.len(), line_end(&text, start));
                count += 1;
            }
            proptest::prop_assert_eq!(count, text.split('\n').count());
        }
    }
}
