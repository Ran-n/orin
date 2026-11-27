// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:47.622957
//+ Revised: 	2026/11/25 19:51:06.621422
// -----------------------------------------------------------------------------

//! Which line a file is shown from: told to whoever remembers it, and put back when it opens.
//!
//! Doesn't own: remembering it, or following the caret (`reveal.rs`).

use super::TextEditor;
use crate::theme;
use gpui::{point, px};

/// A line whose top is this much of a line above the screen's edge still counts as shown, so
/// rounding never loses one.
const ROUNDING: f32 = 0.01;

/// The line to show the text from once it is first laid out, and where the caret was when it was
/// asked for.
pub(super) struct Opening {
    line: usize,
    caret: usize,
}

impl TextEditor {
    /// Show the text from `line` (counted from 0) when it is first laid out; the last line when
    /// there are fewer. A caret moved before then wins: it is brought into view instead.
    pub fn open_at_line(&mut self, line: usize) {
        self.opening = Some(Opening {
            line,
            caret: self.caret(),
        });
    }

    /// The first line on screen, counted from 0; `None` until the text has been laid out where it
    /// opens.
    pub fn first_visible_line(&self) -> Option<usize> {
        let drawn = self.scroll.bounds().size.height > px(0.);
        if !drawn || self.opening.is_some() {
            return None;
        }
        let line = theme::CODE_LINE * self.drawn_scale.get();
        let above = -f32::from(self.scroll.offset().y) / line;
        Some((above + ROUNDING).max(0.) as usize)
    }

    /// Scroll to the line the text opens at, once; `true` when the view moved and must be drawn
    /// again.
    pub(super) fn settle_opening(&mut self) -> bool {
        if self.scroll.bounds().size.height <= px(0.) {
            return false;
        }
        let Some(opening) = self.opening.take() else {
            return false;
        };
        if self.caret() != opening.caret {
            return false;
        }
        // The caret may be anywhere else: it is not followed until it moves.
        self.shown_caret = Some(opening.caret);
        let line = opening.line.min(self.line_count().saturating_sub(1));
        let before = self.scroll.offset();
        let offset = point(before.x, px(-(line as f32) * self.geometry().line));
        self.scroll.set_offset(offset);
        offset != before
    }
}
