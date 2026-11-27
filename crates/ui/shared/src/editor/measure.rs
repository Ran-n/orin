// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:56:14.144011
//+ Revised: 	2026/11/25 19:51:06.450806
// -----------------------------------------------------------------------------

//! How big a text is: its lines and their widths, counted once per change rather than every
//! frame, so drawing an unchanged file costs the same however long it is.

use super::{TextEditor, paint::Geometry};
use crate::{long_line::shown_len, theme};
use gpui::{Pixels, px};

/// A character's width, estimated to size a file's canvas before its lines are shaped.
pub(super) const CHARACTER_WIDTH: f32 = 8.0;
const FILE_ROOM_RIGHT: f32 = 80.0;
const MIN_FILE_WIDTH: f32 = 200.0;
/// Room right of a file's widest line as drawn, so the caret after it shows.
const ROOM_AFTER_WIDEST: f32 = 48.0;

#[derive(Default)]
pub(super) struct Measured {
    /// The text's revision these belong to; `None` before the first count.
    revision: Option<u64>,
    lines: usize,
    /// The longest line as drawn, in characters.
    longest: usize,
    /// The widest line drawn so far, and the text scale it was drawn at.
    widest: (Pixels, f32),
}

impl TextEditor {
    /// Count the text again if it changed since the last count.
    pub(super) fn measure_text(&mut self) {
        let revision = self.buffer().revision();
        if self.measured.revision == Some(revision) {
            return;
        }
        let text = self.buffer().text();
        self.measured = Measured {
            revision: Some(revision),
            lines: text.split('\n').count(),
            longest: text
                .lines()
                .map(|line| line[..shown_len(line)].chars().count())
                .max()
                .unwrap_or(0),
            // Kept: the canvas narrowing between two key presses would scroll the view away from
            // a caret far to the right. Room left by a deleted line does no harm.
            widest: self.measured.widest,
        };
    }

    /// How many lines the text has, as last counted.
    pub(super) fn line_count(&self) -> usize {
        self.measured.lines
    }

    /// Note the widest line drawn this frame. True when a file's canvas must grow to show it.
    pub(super) fn note_widest(&mut self, drawn: Pixels) -> bool {
        let before = self.content_width();
        let scale = theme::metric(1.0);
        let known = match self.measured.widest {
            (widest, at) if at == scale => widest,
            _ => px(0.),
        };
        self.measured.widest = (known.max(drawn), scale);
        self.document().is_some() && self.content_width() > before
    }

    /// Wide enough for a file's longest line, which scrolls sideways rather than wrapping: an
    /// estimate from its characters, and never less than the lines measured as drawn, since wide
    /// characters and tabs take more than the estimate.
    pub(super) fn content_width(&self) -> f32 {
        let estimated = self.measured.longest as f32 * theme::metric(CHARACTER_WIDTH)
            + theme::metric(FILE_ROOM_RIGHT);
        let (widest, _) = self.measured.widest;
        let drawn = Geometry::current(self.gutter()).left
            + f32::from(widest)
            + theme::metric(ROOM_AFTER_WIDEST);
        estimated.max(drawn).max(MIN_FILE_WIDTH)
    }
}
