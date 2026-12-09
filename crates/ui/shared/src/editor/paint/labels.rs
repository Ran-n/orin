// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:41.260624
//+ Revised: 	2026/11/30 05:42:00.689379
// -----------------------------------------------------------------------------

//! Muted text the editor draws beside or in place of the content.

use super::RowPlace;
use crate::theme;
use gpui::{App, ShapedLine, TextRun, Window, rgb};

/// A run of `len` bytes in the muted colour, in the window's font.
fn muted_run(len: usize, window: &Window) -> TextRun {
    TextRun {
        len,
        font: window.text_style().font(),
        color: rgb(theme::colors().muted).into(),
        background_color: None,
        underline: None,
        strikethrough: None,
    }
}

pub(super) fn paint_number(number: usize, place: RowPlace, window: &mut Window, cx: &mut App) {
    let label = muted_line(number.to_string(), theme::LINE_NUMBER_TEXT, window);
    paint_label(&label, place, window, cx);
}

/// An empty prompt's placeholder, or the ghost text after a prompt's text: muted, at the text's size.
pub(super) fn paint_placeholder(text: &str, place: RowPlace, window: &mut Window, cx: &mut App) {
    let label = muted_line(text.to_owned(), theme::CODE_TEXT, window);
    paint_label(&label, place, window, cx);
}

/// `text` shaped at `size` in the muted colour.
fn muted_line(text: String, size: f32, window: &Window) -> ShapedLine {
    let run = muted_run(text.len(), window);
    window
        .text_system()
        .shape_line(text.into(), theme::scaled(size), &[run], None)
}

/// Paint `label` at `place`; one that can't be painted is logged.
fn paint_label(label: &ShapedLine, place: RowPlace, window: &mut Window, cx: &mut App) {
    if let Err(error) = label.paint(place.origin, place.height, window, cx) {
        tracing::warn!(%error, "Editor label could not be painted");
    }
}
