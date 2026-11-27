// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 16:29:05.432434
//+ Revised: 	2026/11/25 19:51:05.564553
// -----------------------------------------------------------------------------

//! How much of a very long line is drawn. A minified file is one line, and shaping all of it takes
//! long enough to hold up every key, so a line is drawn as far as code is coloured, with a mark
//! where it is cut. How wide that is tells the widest of many lines.

use orin_syntax::MAX_LINE;
use std::borrow::Cow;

/// What a line cut short ends in.
pub(crate) const CUT_MARK: &str = "…";

/// `line` as it is drawn: whole, or its first [`MAX_LINE`] bytes and the mark.
pub(crate) fn drawn(line: &str) -> Cow<'_, str> {
    let shown = shown_len(line);
    if shown == line.len() {
        return Cow::Borrowed(line);
    }
    Cow::Owned(format!("{}{CUT_MARK}", &line[..shown]))
}

/// How many bytes of `line` are drawn.
pub(crate) fn shown_len(line: &str) -> usize {
    char_floor(line, MAX_LINE)
}

/// How many columns `line` takes as it is drawn: what tells the widest of many lines without
/// shaping them all. A font may draw a character otherwise, so it is no width in pixels.
pub(crate) fn drawn_columns(line: &str) -> usize {
    let shown = &line[..shown_len(line)];
    let columns = if shown.is_ascii() {
        shown.len()
    } else {
        shown.chars().map(columns).sum()
    };
    columns + usize::from(shown.len() < line.len())
}

/// The columns of one character: two for the wide ones (Unicode's East Asian Width), none for a
/// mark drawn on the character before it.
fn columns(character: char) -> usize {
    match character {
        // Combining marks, zero-width characters and variation selectors.
        '\u{300}'..='\u{36f}' | '\u{200b}'..='\u{200f}' | '\u{fe00}'..='\u{fe0f}' => 0,
        // Hangul, CJK, kana, full-width forms and emoji.
        '\u{1100}'..='\u{115f}'
        | '\u{2e80}'..='\u{303e}'
        | '\u{3041}'..='\u{a4cf}'
        | '\u{a960}'..='\u{a97f}'
        | '\u{ac00}'..='\u{d7a3}'
        | '\u{f900}'..='\u{faff}'
        | '\u{fe30}'..='\u{fe6f}'
        | '\u{ff01}'..='\u{ff60}'
        | '\u{ffe0}'..='\u{ffe6}'
        | '\u{1f300}'..='\u{1f64f}'
        | '\u{1f680}'..='\u{1f6ff}'
        | '\u{1f900}'..='\u{1faff}'
        | '\u{20000}'..='\u{3fffd}' => 2,
        _ => 1,
    }
}

/// `offset`, moved back onto a character boundary of `line` and into it.
pub(crate) fn char_floor(line: &str, offset: usize) -> usize {
    let mut offset = offset.min(line.len());
    while !line.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_a_line_is_cut_on_a_character_and_marked() {
        let odd = format!("x{}", "é".repeat(MAX_LINE));
        let cut = drawn(&odd);
        assert_eq!(cut.len(), MAX_LINE - 1 + CUT_MARK.len());
        assert!(cut.ends_with(CUT_MARK));
        assert_eq!(shown_len(&odd), MAX_LINE - 1);
    }

    #[test]
    fn unit_wide_characters_take_two_columns_and_marks_none() {
        for (line, columns) in [
            ("", 0),
            ("plain", 5),
            ("é", 1),
            ("e\u{301}", 1),
            ("あ漢한", 6),
            ("ａ🌱", 4),
        ] {
            assert_eq!(drawn_columns(line), columns, "{line:?}");
        }
    }

    #[test]
    fn unit_only_the_drawn_part_of_a_line_and_its_mark_take_columns() {
        let huge = "x".repeat(MAX_LINE * 2);
        assert_eq!(drawn_columns(&huge), MAX_LINE + 1);
    }

    #[test]
    fn unit_a_line_within_the_limit_is_drawn_whole() {
        for line in ["", "short", &"x".repeat(MAX_LINE)] {
            assert!(matches!(drawn(line), Cow::Borrowed(whole) if whole == line));
        }
    }
}
