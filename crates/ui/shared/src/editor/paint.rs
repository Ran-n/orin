// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 17:39:10.329295
//+ Revised: 	2026/11/25 19:51:06.565074
// -----------------------------------------------------------------------------

//! Text shaping, line numbers, selection, and caret share the same native geometry.

mod band;
mod draw;
mod labels;
mod layout;
mod line;
mod marks;
mod runs;
mod wrapped;

pub use line::EditorLine;
#[cfg(all(test, feature = "test-support"))]
pub(crate) use runs::code_runs;

use super::TextEditor;
use crate::theme;
use gpui::{
    Bounds, ElementInputHandler, Entity, Pixels, Point, ShapedLine, Window, canvas, fill, point,
    prelude::*, px, rgb, size,
};

const CARET_WIDTH: f32 = 1.5;

/// What the editor shows left of the text: line numbers for a file, nothing for a prompt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gutter {
    LineNumbers,
    Hidden,
}

/// Editor geometry at the active text size, shared by painting and pointer hit-testing.
#[derive(Clone, Copy, Debug)]
pub struct Geometry {
    pub line: f32,
    pub top: f32,
    /// Left edge of the text: past the line numbers when a file is open.
    pub left: f32,
    pub number_left: f32,
}

impl Geometry {
    pub fn current(gutter: Gutter) -> Self {
        Self {
            line: theme::metric(theme::CODE_LINE),
            top: theme::metric(theme::CODE_PADDING),
            left: theme::metric(match gutter {
                Gutter::LineNumbers => theme::GUTTER,
                Gutter::Hidden => theme::CODE_PADDING,
            }),
            number_left: theme::metric(theme::CODE_PADDING),
        }
    }
}

impl TextEditor {
    /// A file's lines are numbered; a prompt's are not.
    pub fn gutter(&self) -> Gutter {
        if self.document().is_some() {
            Gutter::LineNumbers
        } else {
            Gutter::Hidden
        }
    }

    /// This editor's geometry at the active text size.
    pub fn geometry(&self) -> Geometry {
        Geometry::current(self.gutter())
    }
}

/// Where a row of text is drawn: its top-left corner and its height.
#[derive(Clone, Copy)]
struct RowPlace {
    origin: Point<Pixels>,
    height: Pixels,
}

/// A file line as one frame draws it: its number, the line and its shaped text, and the top-left
/// corner of its row.
#[derive(Clone, Copy)]
struct PlacedLine<'a> {
    number: usize,
    entry: &'a EditorLine,
    line: &'a ShapedLine,
    origin: Point<Pixels>,
}

/// The editor's text: laid out in the first pass, drawn in the second.
pub fn text_canvas(entity: Entity<TextEditor>) -> impl IntoElement + gpui::Styled {
    canvas(
        move |bounds, window, cx| {
            entity.update(cx, |view, cx| {
                layout::layout_lines(view, bounds, window, cx)
            });
            entity
        },
        move |bounds, entity, window, cx| {
            let focus = entity.read(cx).focus.clone();
            window.handle_input(&focus, ElementInputHandler::new(bounds, entity.clone()), cx);
            entity.update(cx, |view, cx| draw::paint_lines(view, bounds, window, cx));
        },
    )
}

/// The caret, with its top-left corner at `origin`.
fn paint_caret(origin: Point<Pixels>, window: &mut Window) {
    let caret = size(px(CARET_WIDTH), theme::scaled(theme::CARET_HEIGHT));
    window.paint_quad(fill(
        Bounds::new(point(origin.x, origin.y), caret),
        rgb(theme::colors().accent),
    ));
}
