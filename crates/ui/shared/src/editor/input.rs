/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 17:39:09.619250
+ Revised: 	2026/12/02 16:35:30.555281
*/

//! Platform text services use UTF-16; file buffers use validated UTF-8 offsets.

use super::{CaretEnd, TextEditor};
use gpui::{Bounds, Context, EntityInputHandler, Pixels, Point, UTF16Selection, Window};
use orin_editor::{byte_to_utf16, utf16_to_byte};
use std::ops::Range;

impl EntityInputHandler for TextEditor {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let text = self.buffer().text();
        let start = utf16_to_byte(text, range.start);
        let end = utf16_to_byte(text, range.end).max(start);
        *adjusted = Some(byte_to_utf16(text, start)..byte_to_utf16(text, end));
        Some(text[start..end].into())
    }
    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let range = self.buffer().selection();
        let text = self.buffer().text();
        Some(UTF16Selection {
            range: byte_to_utf16(text, range.start)..byte_to_utf16(text, range.end),
            reversed: self.caret_end == CaretEnd::Start,
        })
    }
    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        let text = self.buffer().text();
        self.marked
            .clone()
            .map(|range| byte_to_utf16(text, range.start)..byte_to_utf16(text, range.end))
    }
    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.marked = None;
        cx.notify();
    }
    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = self.input_range(range);
        if self.type_pair(&range, text, cx) {
            return;
        }
        if self.try_replace(range, text, cx).is_ok() {
            self.marked = None;
        }
    }
    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = self.input_range(range);
        if self.is_masked() {
            self.compose_masked(range, text, cx);
            return;
        }
        let start = range.start;
        if self.try_replace(range, text, cx).is_err() {
            return;
        }
        self.marked = (!text.is_empty()).then_some(start..start + text.len());
        if let Some(selected) = selected {
            self.select(inserted_selection(start, text, selected), cx);
        }
    }
    /// Where the text starting `range` is drawn, so an input method's candidates open beside it.
    fn bounds_for_range(
        &mut self,
        range: Range<usize>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let start = utf16_to_byte(self.buffer().text(), range.start);
        self.caret_bounds(start, bounds)
    }
    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        Some(byte_to_utf16(self.buffer().text(), self.offset_at(point)))
    }
}

/// The bytes `selected` (UTF-16 offsets into `text`) covers, where `text` was inserted at `start`.
fn inserted_selection(start: usize, text: &str, selected: Range<usize>) -> Range<usize> {
    let from = start + utf16_to_byte(text, selected.start);
    let to = start + utf16_to_byte(text, selected.end);
    from..to
}

impl TextEditor {
    /// An input method's composition in a masked field: kept beside the buffer like typed text,
    /// drawn as bullets, and marked so the commit replaces it. The caret stays at its end: a
    /// selection inside the composition would point into bullets the method never drew.
    fn compose_masked(&mut self, range: Range<usize>, text: &str, cx: &mut Context<Self>) {
        let start = range.start;
        if self.try_replace(range, text, cx).is_err() {
            return;
        }
        self.marked = (!text.is_empty()).then(|| start..self.caret());
    }

    fn input_range(&self, range: Option<Range<usize>>) -> Range<usize> {
        let text = self.buffer().text();
        range
            .map(|range| utf16_to_byte(text, range.start)..utf16_to_byte(text, range.end))
            .or_else(|| self.marked.clone())
            .unwrap_or_else(|| self.buffer().selection())
    }
}
