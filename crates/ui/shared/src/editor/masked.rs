// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:28:01.503008
//+ Revised: 	2026/11/29 23:28:01.503008
// -----------------------------------------------------------------------------

//! A masked field, for passwords and recovery codes: the buffer, which everything else draws,
//! measures, selects and hands to the system's text services, holds one bullet per grapheme, and
//! the text itself is kept beside it, out of every place a test driver, a log or the clipboard
//! could read. It is one line, copy and cut do nothing, and it keeps no undo history. Its owner
//! may show the text for a moment (a password's eye): the buffer holds it then, and bullets again
//! once hidden.

use super::TextEditor;
use crate::controls::Controls;
use gpui::Context;
use orin_editor::EditorError;
use std::{fmt, ops::Range};
use unicode_segmentation::UnicodeSegmentation;

/// What a masked field draws for each grapheme.
pub const BULLET: &str = "\u{2022}";

/// Whether a masked field shows its text or bullets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Reveal {
    #[default]
    Bullets,
    Text,
}

/// The text of a masked field; `Debug` never shows it.
#[derive(Default)]
pub(super) struct Hidden {
    text: String,
    reveal: Reveal,
}

impl fmt::Debug for Hidden {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Hidden(redacted)")
    }
}

impl Hidden {
    /// The byte offset in the text of buffer byte `offset`: the same while the text is shown,
    /// else the start of the grapheme whose bullet starts there.
    fn text_offset(&self, offset: usize) -> usize {
        if self.reveal == Reveal::Text {
            return offset.min(self.text.len());
        }
        let index = offset / BULLET.len();
        self.text
            .grapheme_indices(true)
            .nth(index)
            .map_or(self.text.len(), |(start, _)| start)
    }

    /// Replace the text under the buffer's `range` with `typed` (its line breaks left out); where
    /// the caret goes in the buffer comes back.
    fn replace(&mut self, range: &Range<usize>, typed: &str) -> usize {
        let (start, end) = (self.text_offset(range.start), self.text_offset(range.end));
        let typed: String = typed
            .chars()
            .filter(|c| !matches!(c, '\n' | '\r'))
            .collect();
        self.text.replace_range(start..end, &typed);
        self.buffer_offset(start + typed.len())
    }

    /// Where text byte `offset` is in the buffer.
    fn buffer_offset(&self, offset: usize) -> usize {
        match self.reveal {
            Reveal::Text => offset,
            Reveal::Bullets => self.text[..offset].graphemes(true).count() * BULLET.len(),
        }
    }

    /// What the buffer holds: the text while shown, else one bullet per grapheme.
    fn drawn(&self) -> String {
        match self.reveal {
            Reveal::Text => self.text.clone(),
            Reveal::Bullets => BULLET.repeat(self.text.graphemes(true).count()),
        }
    }
}

impl TextEditor {
    /// A one-line field whose text is drawn as bullets and read only by its owner.
    pub fn masked_prompt(id: &str, controls: Controls, cx: &mut Context<Self>) -> Self {
        let mut field = Self::prompt(id, controls, cx);
        field.masked = Some(Hidden::default());
        field
    }

    pub fn is_masked(&self) -> bool {
        self.masked.is_some()
    }

    /// The text of a masked field, for its owner to send; `None` for any other editor.
    pub fn masked_text(&self) -> Option<&str> {
        self.masked.as_ref().map(|hidden| hidden.text.as_str())
    }

    /// Empty the field, a masked one included.
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        let all = 0..self.buffer().text().len();
        self.replace(all, "", cx);
    }

    /// An edit of a masked field: the text changes beside the buffer, which is drawn again as
    /// bullets, with the caret after what was typed.
    pub(super) fn replace_masked(
        &mut self,
        range: Range<usize>,
        typed: &str,
        cx: &mut Context<Self>,
    ) -> Result<(), EditorError> {
        let Some(hidden) = self.masked.as_mut() else {
            return Ok(());
        };
        let caret = hidden.replace(&range, typed);
        let drawn = hidden.drawn();
        self.redraw_masked(&drawn, caret, cx)
    }

    /// Show a masked field's text, or bullets again; the caret stays after the same grapheme.
    pub fn reveal(&mut self, reveal: Reveal, cx: &mut Context<Self>) {
        let caret = self.caret();
        let Some(hidden) = self.masked.as_mut() else {
            return;
        };
        let at = hidden.text_offset(caret);
        hidden.reveal = reveal;
        let (drawn, caret) = (hidden.drawn(), hidden.buffer_offset(at));
        if let Err(error) = self.redraw_masked(&drawn, caret, cx) {
            self.refuse(&error, cx);
        }
    }

    /// The field's reveal, `Bullets` for any other editor.
    pub fn revealed(&self) -> Reveal {
        self.masked
            .as_ref()
            .map_or(Reveal::Bullets, |hidden| hidden.reveal)
    }

    /// Put `drawn` in the buffer, with the caret at `caret`.
    fn redraw_masked(
        &mut self,
        drawn: &str,
        caret: usize,
        cx: &mut Context<Self>,
    ) -> Result<(), EditorError> {
        let all = 0..self.buffer().text().len();
        let buffer = self.buffer_mut();
        buffer.replace(all, drawn)?;
        buffer.set_selection(caret..caret)?;
        self.anchor = caret;
        self.marked = None;
        self.settle_error();
        cx.notify();
        Ok(())
    }
}

#[cfg(test)]
mod tests;
