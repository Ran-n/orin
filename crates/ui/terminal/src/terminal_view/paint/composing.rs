// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 16:29:26.601534
//+ Revised: 	2026/11/25 19:51:08.884651
// -----------------------------------------------------------------------------

//! What an input method is composing, drawn at the cursor until it is committed.

use super::{Grid, UNDERLINE};
use crate::{terminal_view::TerminalView, theme};
use gpui::{App, Bounds, Pixels, TextRun, UnderlineStyle, Window, fill, point, px, rgb, size};

/// Draws what `view` is composing, underlined, over the screen drawn in `bounds`, and answers
/// how wide it is.
pub(super) fn paint(
    view: &TerminalView,
    grid: &Grid,
    bounds: Bounds<Pixels>,
    (window, cx): (&mut Window, &mut App),
) -> Pixels {
    let Some(text) = shown(&view.composition, view.snapshot.scrollback) else {
        return px(0.);
    };
    let (row, column) = view.snapshot.cursor;
    let cell = grid.cell_origin(bounds, usize::from(row), column);
    let run = run(grid, text);
    let text = text.to_owned().into();
    let line = window
        .text_system()
        .shape_line(text, grid.text, &[run], None);
    // Near the end of its row it moves back, so its end is always on screen.
    let furthest = (bounds.right() - line.width).max(bounds.left());
    let origin = point(cell.x.min(furthest), cell.y);
    let ground = Bounds::new(origin, size(line.width, grid.line));
    window.paint_quad(fill(ground, rgb(theme::colors().background)));
    if let Err(error) = line.paint(origin, grid.line, window, cx) {
        tracing::warn!(%error, "Composed text could not be painted");
    }
    origin.x + line.width - cell.x
}

/// What of `composition` is drawn: nothing in the history, which the cursor isn't in.
fn shown(composition: &str, scrollback: usize) -> Option<&str> {
    (scrollback == 0)
        .then(|| composition.lines().next())
        .flatten()
        .filter(|text| !text.is_empty())
}

/// How `text` is written: as typed text, underlined as not yet committed.
fn run(grid: &Grid, text: &str) -> TextRun {
    TextRun {
        len: text.len(),
        font: grid.font.clone(),
        color: rgb(theme::colors().text).into(),
        background_color: None,
        underline: Some(UnderlineStyle {
            thickness: UNDERLINE,
            color: None,
            wavy: false,
        }),
        strikethrough: None,
    }
}

#[cfg(test)]
mod tests {
    use super::{run, shown};
    use crate::terminal_view::paint::tests::grid;

    #[test]
    fn regression_what_is_being_composed_is_drawn_underlined() {
        // Nothing showed until it was committed.
        assert_eq!(shown("にほ", 0), Some("にほ"));
        let run = run(&grid(), "にほ");
        assert_eq!(run.len, "にほ".len());
        assert!(run.underline.is_some());
    }

    #[test]
    fn unit_nothing_is_drawn_without_a_composition_or_in_the_history() {
        assert_eq!(shown("", 0), None);
        assert_eq!(shown("にほ", 3), None);
    }
}
