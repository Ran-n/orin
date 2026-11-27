// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:52.448244
//+ Revised: 	2026/11/25 19:51:07.061556
// -----------------------------------------------------------------------------

//! The mouse: a click places the caret, Shift+click extends the selection, a double click selects
//! a word, a triple click the line, and dragging selects.

use super::TextEditor;
use crate::editor::{CaretEnd, Place};
use gpui::{Context, MouseDownEvent, MouseMoveEvent, Window};
use orin_editor::{line_end, line_start, word_at};
use std::ops::Range;

impl TextEditor {
    pub fn mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus);
        let place = self.place_at(event.position);
        self.dragging = true;
        if event.modifiers.shift {
            return self.extend_selection(place.offset, cx);
        }
        self.click(place, event.click_count, cx);
    }

    /// What a click of `count` at `place` does: a word for two, a line for three, and otherwise
    /// the caret.
    fn click(&mut self, place: Place, count: usize, cx: &mut Context<Self>) {
        let position = place.offset;
        match count {
            2 => self.select_whole(word_at(self.buffer().text(), position), cx),
            3 => self.select_whole(self.whole_line_at(position), cx),
            _ => {
                self.move_caret(position, cx);
                // A click at the left edge of a wrapped row puts the caret on that row.
                self.wrap_side = self.wrap_side_at(place);
            }
        }
    }

    pub fn mouse_move(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        // The button can come up where no window hears of it.
        self.dragging = self.dragging && event.dragging();
        if self.dragging {
            let position = self.offset_at(event.position);
            self.select(self.anchor.min(position)..self.anchor.max(position), cx);
            self.caret_end = CaretEnd::of(position, self.anchor);
        }
    }

    /// Select `range` from its start, so a following Shift move extends its end.
    fn select_whole(&mut self, range: Range<usize>, cx: &mut Context<Self>) {
        self.dragging = false;
        self.anchor = range.start;
        self.select(range, cx);
    }

    /// The line holding `position`, with its line break when it has one.
    fn whole_line_at(&self, position: usize) -> Range<usize> {
        let text = self.buffer().text();
        let end = line_end(text, position);
        let end = text[end..].find('\n').map_or(end, |index| end + index + 1);
        line_start(text, position)..end
    }
}
