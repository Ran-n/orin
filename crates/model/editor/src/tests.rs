// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:50.835757
//+ Revised: 	2026/11/17 22:27:50.835757
// -----------------------------------------------------------------------------

//! The editing commands, each checked on the text it produces and the selection it leaves.

mod brackets;
mod buffer_apply;
mod comments;
mod find;
mod indent;
mod line_edits;
mod lines;
mod pairs;
mod words;

use crate::TextEdit;
use std::ops::Range;

/// The text after `edit`, with `|` at an empty selection or `[` `]` around a selection.
pub(super) fn shown(text: &str, edit: &TextEdit) -> String {
    marked(&edit.applied_to(text), &edit.selection)
}

/// `text` with `|` at an empty `selection` or `[` `]` around it.
pub(super) fn marked(text: &str, selection: &Range<usize>) -> String {
    let mut shown = text.to_owned();
    if selection.is_empty() {
        shown.insert(selection.start, '|');
    } else {
        shown.insert(selection.end, ']');
        shown.insert(selection.start, '[');
    }
    shown
}

/// Split `marked` text into the text and its selection (`|`, or `[` and `]`).
pub(super) fn parse(marked: &str) -> (String, Range<usize>) {
    if let Some(cursor) = marked.find('|') {
        return (marked.replacen('|', "", 1), cursor..cursor);
    }
    let start = marked.find('[').expect("a cursor or a selection");
    let end = marked.find(']').expect("a selection end") - 1;
    (marked.replacen('[', "", 1).replacen(']', "", 1), start..end)
}
