// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:24.417221
//+ Revised: 	2026/11/25 19:50:55.754636
// -----------------------------------------------------------------------------

//! Turning the parser's cells into the styled runs a view draws.

use super::screen::{ScreenRow, ScreenSpan};

/// The 16 colours programs name by number.
const ANSI: [[u8; 3]; 16] = [
    [0, 0, 0],
    [205, 0, 0],
    [0, 205, 0],
    [205, 205, 0],
    [0, 0, 238],
    [205, 0, 205],
    [0, 205, 205],
    [229, 229, 229],
    [127, 127, 127],
    [255, 0, 0],
    [0, 255, 0],
    [255, 255, 0],
    [92, 92, 255],
    [255, 0, 255],
    [0, 255, 255],
    [255, 255, 255],
];
/// The brightness steps of each channel in the 6x6x6 colour cube (indexes 16 to 231).
const LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];
const CUBE_START: u8 = 16;
/// The 24 greys that follow the cube start here and rise by `GREY_STEP`.
const GREY_START: u8 = 232;
const GREY_BASE: u8 = 8;
const GREY_STEP: u8 = 10;

pub(super) fn screen_row(screen: &vt100::Screen, row: u16, cols: u16) -> ScreenRow {
    let mut result = ScreenRow::default();
    for col in 0..cols {
        let cell = screen.cell(row, col).expect("validated terminal cell");
        if cell.is_wide_continuation() {
            continue;
        }
        let span = cell_span(cell, col);
        if let Some(previous) = result
            .spans
            .last_mut()
            .filter(|previous| same_style(previous, &span) && joinable(previous, &span))
        {
            previous.text.push_str(&span.text);
            previous.columns += span.columns;
        } else {
            result.spans.push(span);
        }
    }
    result
}

fn cell_span(cell: &vt100::Cell, column: u16) -> ScreenSpan {
    let text = cell.contents();
    ScreenSpan {
        column,
        columns: if cell.is_wide() { 2 } else { 1 },
        text: if text.is_empty() {
            " ".into()
        } else {
            text.to_owned()
        },
        foreground: color(cell.fgcolor()),
        background: color(cell.bgcolor()),
        bold: cell.bold(),
        underline: cell.underline(),
        italic: cell.italic(),
        inverse: cell.inverse(),
        single: !cell.is_wide() && text.chars().nth(1).is_none(),
    }
}

/// Two cells share a span only when both hold one character in one column: a wide or combined
/// character takes a span of its own, so a view can place every character by its column whatever
/// its glyph's width.
fn joinable(previous: &ScreenSpan, span: &ScreenSpan) -> bool {
    previous.is_one_character_per_column() && span.is_one_character_per_column()
}

fn same_style(left: &ScreenSpan, right: &ScreenSpan) -> bool {
    left.foreground == right.foreground
        && left.background == right.background
        && left.bold == right.bold
        && left.underline == right.underline
        && left.italic == right.italic
        && left.inverse == right.inverse
}

fn color(color: vt100::Color) -> Option<[u8; 3]> {
    match color {
        vt100::Color::Default => None,
        vt100::Color::Rgb(red, green, blue) => Some([red, green, blue]),
        vt100::Color::Idx(index) => Some(indexed_color(index)),
    }
}

fn indexed_color(index: u8) -> [u8; 3] {
    if index < CUBE_START {
        return ANSI[usize::from(index)];
    }
    if index < GREY_START {
        let cube = usize::from(index - CUBE_START);
        return [LEVELS[cube / 36], LEVELS[cube / 6 % 6], LEVELS[cube % 6]];
    }
    [GREY_BASE + (index - GREY_START) * GREY_STEP; 3]
}
