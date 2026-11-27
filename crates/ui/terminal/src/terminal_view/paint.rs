// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:45.423599
//+ Revised: 	2026/11/25 19:51:08.717475
// -----------------------------------------------------------------------------

//! Drawing the terminal's screen and cursor, and telling the shell how much room it has.
//!
//! Every span is drawn at its column, so a glyph wider or narrower than its cell (a wide character,
//! a fallback font) never shifts the rest of its row. Doesn't own: what is on the screen
//! (`orin-terminal`).

mod composing;
#[cfg(test)]
mod tests;

use super::TerminalView;
use crate::theme;
use gpui::{
    App, Bounds, Context, ElementInputHandler, Entity, Font, FontFeatures, FontStyle, FontWeight,
    Pixels, Point, Rgba, TextRun, UnderlineStyle, Window, canvas, fill, font, point, prelude::*,
    px, rgb, rgba, size,
};
use orin_terminal::ScreenSpan;
use std::{ops::RangeInclusive, sync::Arc};

/// The sizes a shell can be told it has, however small or large its pane.
const COLUMNS: RangeInclusive<f32> = 2.0..=500.0;
const ROWS: RangeInclusive<f32> = 1.0..=200.0;
/// The character whose width every cell of a fixed-width font has.
const CELL_CHARACTER: char = '0';
const UNDERLINE: Pixels = px(1.);

/// How many cells of `cell` pixels fit in `length`, within `limits`.
fn cells(length: Pixels, cell: Pixels, limits: RangeInclusive<f32>) -> u16 {
    let fit = (length / cell).floor();
    fit.clamp(*limits.start(), *limits.end()) as u16
}

fn color(value: [u8; 3]) -> Rgba {
    rgb(u32::from_be_bytes([0, value[0], value[1], value[2]]))
}

/// The font the screen is drawn in, and the size of one of its cells.
struct Grid {
    font: Font,
    text: Pixels,
    cell: Pixels,
    line: Pixels,
}

impl Grid {
    fn measured(window: &Window) -> Self {
        let mut font = font(theme::code_font());
        // A ligature is one glyph over several columns; placing glyphs by column needs one each.
        let off = |feature: &str| (feature.to_owned(), 0);
        font.features = FontFeatures(Arc::new(vec![off("calt"), off("liga")]));
        let text = theme::scaled(theme::CODE_TEXT);
        let cell = cell_width(&font, text, window);
        Self {
            font,
            text,
            cell,
            line: px(theme::metric(theme::TERMINAL_LINE)),
        }
    }

    /// Where the cell at `row` and `column` starts in a screen drawn in `bounds`.
    fn cell_origin(&self, bounds: Bounds<Pixels>, row: usize, column: u16) -> Point<Pixels> {
        point(
            bounds.left() + self.cell * f32::from(column),
            bounds.top() + self.line * row as f32,
        )
    }

    /// How a span is written: its weight, slant, underline and colour.
    fn run(&self, span: &ScreenSpan) -> TextRun {
        let mut font = self.font.clone();
        if span.bold {
            font.weight = FontWeight::BOLD;
        }
        if span.italic {
            font.style = FontStyle::Italic;
        }
        TextRun {
            len: span.text.len(),
            font,
            color: span_colors(span).0.into(),
            background_color: None,
            underline: span.underline.then_some(UnderlineStyle {
                thickness: UNDERLINE,
                color: None,
                wavy: false,
            }),
            strikethrough: None,
        }
    }

    /// The width each glyph of `span` is placed at; a wide or combined character keeps its own.
    fn glyph_width(&self, span: &ScreenSpan) -> Option<Pixels> {
        span.is_one_character_per_column().then_some(self.cell)
    }
}

/// How wide one cell is in `font`.
fn cell_width(font: &Font, text: Pixels, window: &Window) -> Pixels {
    let system = window.text_system();
    system
        .advance(system.resolve_font(font), text, CELL_CHARACTER)
        .map(|advance| advance.width)
        .ok()
        .filter(|width| *width > px(0.))
        .unwrap_or_else(|| {
            tracing::debug!(target: "orin::terminal", "the terminal font has no measurable cell");
            px(theme::metric(theme::TERMINAL_CELL))
        })
}

/// The span's text colour, and its background where it isn't the screen's; an inverse span has
/// them swapped.
fn span_colors(span: &ScreenSpan) -> (Rgba, Option<Rgba>) {
    let foreground = span
        .foreground
        .map_or_else(|| rgb(theme::colors().text), color);
    let background = span.background.map(color);
    if !span.inverse {
        return (foreground, background);
    }
    let behind = background.unwrap_or_else(|| rgb(theme::colors().background));
    (behind, Some(foreground))
}

fn paint_span(
    span: &ScreenSpan,
    grid: &Grid,
    origin: Point<Pixels>,
    (window, cx): (&mut Window, &mut App),
) {
    if let Some(background) = span_colors(span).1 {
        let area = size(grid.cell * f32::from(span.columns), grid.line);
        window.paint_quad(fill(Bounds::new(origin, area), background));
    }
    if span.text.trim().is_empty() && !span.underline {
        return;
    }
    let line = window.text_system().shape_line(
        span.text.clone().into(),
        grid.text,
        &[grid.run(span)],
        grid.glyph_width(span),
    );
    if let Err(error) = line.paint(origin, grid.line, window, cx) {
        tracing::warn!(%error, "Terminal text could not be painted");
    }
}

fn paint_screen(view: &TerminalView, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
    let grid = Grid::measured(window);
    for (index, row) in view.snapshot.rows.iter().enumerate() {
        if grid.line * index as f32 >= bounds.size.height {
            break;
        }
        for span in &row.spans {
            let origin = grid.cell_origin(bounds, index, span.column);
            paint_span(span, &grid, origin, (&mut *window, &mut *cx));
        }
    }
    let composed = composing::paint(view, &grid, bounds, (&mut *window, &mut *cx));
    paint_cursor(view, &grid, (bounds, composed), window);
}

/// The cursor in a screen drawn in `bounds`, past the `composed` width of text.
fn paint_cursor(
    view: &TerminalView,
    grid: &Grid,
    (bounds, composed): (Bounds<Pixels>, Pixels),
    window: &mut Window,
) {
    let snapshot = &view.snapshot;
    let shown = snapshot.running && snapshot.cursor_visible && snapshot.scrollback == 0;
    if !shown || !view.focus.is_focused(window) {
        return;
    }
    let (row, column) = snapshot.cursor;
    let cell = grid.cell_origin(bounds, usize::from(row), column);
    let origin = point(cell.x + composed, cell.y);
    window.paint_quad(fill(
        Bounds::new(origin, size(grid.cell, grid.line)),
        rgba(theme::colors().cursor),
    ));
}

impl TerminalView {
    /// Note how many rows and columns the pane now holds, and tell the shell.
    fn fit(&mut self, bounds: Bounds<Pixels>, grid: &Grid, cx: &mut Context<Self>) {
        self.bounds = Some(bounds);
        let columns = cells(bounds.size.width, grid.cell, COLUMNS);
        let rows = cells(bounds.size.height, grid.line, ROWS);
        let size = (rows, columns);
        self.sync.wanted = (self.sync.dimensions != size).then_some(size);
        self.resize_session(cx);
    }

    /// Where the cell under the cursor is, in a screen drawn in `bounds`.
    pub(crate) fn cursor_cell(&self, bounds: Bounds<Pixels>, window: &Window) -> Bounds<Pixels> {
        let grid = Grid::measured(window);
        let (row, column) = self.snapshot.cursor;
        let origin = grid.cell_origin(bounds, usize::from(row), column);
        Bounds::new(origin, size(grid.cell, grid.line))
    }

    pub fn terminal_canvas(entity: Entity<Self>) -> impl IntoElement {
        canvas(
            move |bounds, window, cx| {
                let grid = Grid::measured(window);
                entity.update(cx, |view, cx| view.fit(bounds, &grid, cx));
                entity
            },
            move |bounds, entity, window, cx| {
                let input = entity.clone();
                entity.update(cx, |view, cx| {
                    window.handle_input(&view.focus, ElementInputHandler::new(bounds, input), cx);
                    paint_screen(view, bounds, window, cx);
                });
            },
        )
        .size_full()
    }
}
