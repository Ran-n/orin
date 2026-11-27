// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:41.530168
//+ Revised: 	2026/11/25 19:51:07.448925
// -----------------------------------------------------------------------------

//! Text runs that colour a line of code.

use crate::{long_line::char_floor, theme};
use gpui::{Font, FontStyle, TextRun, rgb};
use orin_syntax::Token;
use std::ops::Range;

/// Text runs for one line: plain text in the theme's text colour, tokens in their code colours,
/// and comments in italics, as in VS Code.
pub fn code_runs(line: &str, tokens: &[(Range<usize>, Token)], font: &Font) -> Vec<TextRun> {
    let mut runs = Vec::new();
    let mut position = 0;
    for (range, token) in tokens {
        // Colours of an earlier version of the line are clipped to the line as it is now.
        let start = char_floor(line, range.start.max(position));
        let end = char_floor(line, range.end);
        if end <= start {
            continue;
        }
        runs.extend((start > position).then(|| plain_run(start - position, font)));
        runs.push(token_run(end - start, *token, font));
        position = end;
    }
    if position < line.len() || runs.is_empty() {
        runs.push(plain_run(line.len() - position, font));
    }
    runs
}

/// `len` bytes of text in the theme's text colour.
fn plain_run(len: usize, font: &Font) -> TextRun {
    run(len, theme::colors().text, font.clone())
}

/// `len` bytes of a token, in its code colour; comments are italic.
fn token_run(len: usize, token: Token, font: &Font) -> TextRun {
    let mut font = font.clone();
    if token == Token::Comment {
        font.style = FontStyle::Italic;
    }
    run(len, theme::colors().syntax.color(token), font)
}

/// `len` bytes in `color` and `font`.
fn run(len: usize, color: u32, font: Font) -> TextRun {
    TextRun {
        len,
        font,
        color: rgb(color).into(),
        background_color: None,
        underline: None,
        strikethrough: None,
    }
}
