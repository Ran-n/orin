// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:43.637064
//+ Revised: 	2026/11/25 19:51:07.887843
// -----------------------------------------------------------------------------

//! Draws the lines of a code block in the colours its tokens have so far.

use super::{long_code::long_code, tokens::code_tokens};
use crate::{long_line, theme};
use gpui::{AnyElement, FontStyle, HighlightStyle, StyledText, div, prelude::*, rgb};
use orin_syntax::Token;
use std::ops::Range;

/// A block of more lines than this builds only the ones on screen.
pub(super) const LONG_CODE: usize = 200;

/// The code's lines, coloured by the fence's language like the editor colours files.
pub(super) fn code_lines(language: Option<&str>, code: &str, line_height: f32) -> Vec<AnyElement> {
    let tokens = code_tokens(language, code);
    if code.split('\n').nth(LONG_CODE).is_some() {
        return long_code(code, tokens, line_height);
    }
    code.split('\n')
        .enumerate()
        .map(|line| {
            let line_tokens = tokens.get(line.0).map_or(&[][..], Vec::as_slice);
            code_line(line, line_tokens, line_height)
        })
        .collect()
}

/// One line of a block: its index in it and its text.
pub(super) fn code_line(
    (index, line): (usize, &str),
    tokens: &[(Range<usize>, Token)],
    line_height: f32,
) -> AnyElement {
    let text = long_line::drawn(line).into_owned();
    let highlights = tokens.iter().map(token_style);
    div()
        // How the tests tell which lines were built.
        .debug_selector(|| format!("code-line-{index}"))
        .whitespace_nowrap()
        .min_h(theme::scaled(line_height))
        .child(StyledText::new(text).with_highlights(highlights))
        .into_any_element()
}

fn token_style((range, token): &(Range<usize>, Token)) -> (Range<usize>, HighlightStyle) {
    let style = HighlightStyle {
        color: Some(rgb(theme::colors().syntax.color(*token)).into()),
        font_style: (*token == Token::Comment).then_some(FontStyle::Italic),
        ..HighlightStyle::default()
    };
    (range.clone(), style)
}
