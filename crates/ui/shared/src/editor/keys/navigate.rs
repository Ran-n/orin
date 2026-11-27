// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:52.519151
//+ Revised: 	2026/11/25 19:51:07.116044
// -----------------------------------------------------------------------------

//! Caret moves: by character, word, line, page and file. Shift selects in every case.

use super::{Press, TextEditor};
use crate::editor::{
    Place, Vertical, WrapSide,
    motion::{Goal, column_of, next, previous, vertical},
};
use gpui::Context;
use orin_editor::{line_end, line_start, smart_home, word_left, word_right};

/// Where a navigation key sends the caret.
struct Destination {
    offset: usize,
    /// The drawn row it was sent to, when the key names one.
    row: Option<usize>,
    /// The column the next Up or Down aims for; only vertical moves have one.
    goal: Option<Goal>,
}

impl Destination {
    fn at(offset: usize) -> Self {
        Self {
            offset,
            row: None,
            goal: None,
        }
    }
}

impl TextEditor {
    pub(super) fn navigate(&mut self, press: Press, cx: &mut Context<Self>) -> bool {
        let Some(Destination {
            offset: position,
            row,
            goal,
        }) = self.destination(press)
        else {
            return false;
        };
        if press.shift {
            self.extend_selection(position, cx);
        } else {
            self.move_caret(position, cx);
        }
        // Both are set after the move, which clears them: the caret belongs to the row it was
        // sent to, and the next vertical move keeps this one's column.
        self.goal = goal;
        self.wrap_side = row.map_or(WrapSide::RowEnd, |row| {
            self.wrap_side_at(Place {
                offset: position,
                row,
            })
        });
        true
    }

    /// `None` when the press isn't a navigation key.
    fn destination(&self, press: Press) -> Option<Destination> {
        if press.alt {
            return None;
        }
        let text = self.buffer().text();
        let cursor = self.caret();
        if press.command {
            return Some(match press.key {
                "left" => Destination::at(word_left(text, cursor)),
                "right" => Destination::at(word_right(text, cursor)),
                "home" => Destination::at(0),
                "end" => Destination::at(text.len()),
                _ => return None,
            });
        }
        self.plain_destination(press)
    }

    fn plain_destination(&self, press: Press) -> Option<Destination> {
        let selection = self.buffer().selection();
        let text = self.buffer().text();
        let cursor = self.caret();
        // Without Shift, an arrow first collapses the selection to that side.
        let collapse = !press.shift && !selection.is_empty();
        Some(match press.key {
            "left" if collapse => Destination::at(selection.start),
            "right" if collapse => Destination::at(selection.end),
            "left" => Destination::at(previous(text, cursor)),
            "right" => Destination::at(next(text, cursor)),
            "home" => self.home(cursor),
            "end" => Destination::at(self.end(cursor)),
            "up" => self.up_or_down(cursor, Vertical::Up),
            "down" => self.up_or_down(cursor, Vertical::Down),
            "pageup" => self.page(cursor, Vertical::Up),
            "pagedown" => self.page(cursor, Vertical::Down),
            _ => return None,
        })
    }

    /// A wrapped prompt moves by the rows as drawn; a file goes to the first non-blank character,
    /// and from there to column 0 (VS Code's smart Home).
    fn home(&self, cursor: usize) -> Destination {
        match self.drawn_row(cursor) {
            Some((row, range)) => Destination {
                row: Some(row),
                ..Destination::at(range.start)
            },
            None if self.is_file() => Destination::at(smart_home(self.buffer().text(), cursor)),
            None => Destination::at(line_start(self.buffer().text(), cursor)),
        }
    }

    fn end(&self, cursor: usize) -> usize {
        match self.drawn_row(cursor) {
            Some((_, range)) => range.end,
            None => line_end(self.buffer().text(), cursor),
        }
    }

    fn up_or_down(&self, cursor: usize, way: Vertical) -> Destination {
        if let Some((place, x)) = self.row_towards(cursor, way) {
            return Destination {
                offset: place.offset,
                row: Some(place.row),
                goal: Some(Goal::X(x)),
            };
        }
        self.lines_away(cursor, way, 1)
    }

    /// Page Up / Page Down: as many lines as the editor shows, keeping the column.
    fn page(&self, cursor: usize, way: Vertical) -> Destination {
        let line = self.geometry().line;
        let shown = f32::from(self.scroll.bounds().size.height);
        self.lines_away(cursor, way, ((shown / line).floor() as usize).max(1))
    }

    /// The caret moved `rows` lines of text `way`, aiming for the column the run of moves began at.
    fn lines_away(&self, cursor: usize, way: Vertical, rows: usize) -> Destination {
        let text = self.buffer().text();
        let column = match self.goal {
            Some(Goal::Column(column)) => column,
            _ => column_of(text, cursor),
        };
        let offset = (0..rows).fold(cursor, |position, _| vertical(text, position, way, column));
        Destination {
            goal: Some(Goal::Column(column)),
            ..Destination::at(offset)
        }
    }
}
