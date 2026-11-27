// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:49.773672
//+ Revised: 	2026/11/25 19:50:53.013188
// -----------------------------------------------------------------------------

//! Moving, copying and deleting the lines a selection touches, as VS Code's Alt+↑/↓,
//! Shift+Alt+↑/↓ and Ctrl+Shift+K do.

use crate::{
    TextEdit,
    lines::{line_end, line_ending, line_range_of, line_start, next_line, shifted},
};
use std::ops::Range;

/// Which way a line command moves or copies the selected lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineDirection {
    Up,
    Down,
}

/// Alt+↑ / Alt+↓: swap the selected lines with the line above or below; `None` at the edge.
pub fn move_lines(
    text: &str,
    selection: &Range<usize>,
    direction: LineDirection,
) -> Option<TextEdit> {
    let block = line_range_of(text, selection);
    match direction {
        LineDirection::Up => move_up(text, selection, block),
        LineDirection::Down => move_down(text, selection, block),
    }
}

fn move_up(text: &str, selection: &Range<usize>, block: Range<usize>) -> Option<TextEdit> {
    let above_end = line_end(text, line_start(text, block.start.checked_sub(1)?));
    let above_start = line_start(text, above_end);
    let (above, ending) = (&text[above_start..above_end], line_ending(text));
    let replaced = format!("{}{ending}{above}", &text[block.clone()]);
    // The line ending taken from above may differ from the one the file uses.
    let moved = above_start as isize - block.start as isize;
    Some(TextEdit::new(
        above_start..block.end,
        replaced,
        shifted(selection, moved),
    ))
}

fn move_down(text: &str, selection: &Range<usize>, block: Range<usize>) -> Option<TextEdit> {
    let below_start = next_line(text, block.end)?;
    let below_end = line_end(text, below_start);
    let (below, ending) = (&text[below_start..below_end], line_ending(text));
    let replaced = format!("{below}{ending}{}", &text[block.clone()]);
    let moved = (below.len() + ending.len()) as isize;
    Some(TextEdit::new(
        block.start..below_end,
        replaced,
        shifted(selection, moved),
    ))
}

/// Shift+Alt+↑ / ↓: copy the selected lines; going down, the selection follows the copy.
pub fn copy_lines(text: &str, selection: &Range<usize>, direction: LineDirection) -> TextEdit {
    let block = line_range_of(text, selection);
    let inserted = format!("{}{}", line_ending(text), &text[block.clone()]);
    let moved = match direction {
        LineDirection::Up => 0,
        LineDirection::Down => inserted.len() as isize,
    };
    TextEdit::new(block.end..block.end, inserted, shifted(selection, moved))
}

/// Ctrl+Shift+K: delete the selected lines with their line ending. The cursor goes to the start
/// of the line that takes their place (the previous line, after deleting the last one).
pub fn delete_lines(text: &str, selection: &Range<usize>) -> TextEdit {
    let block = line_range_of(text, selection);
    let range = match next_line(text, block.end) {
        Some(next) => block.start..next,
        None => end_of_line_before(text, block.start)..block.end,
    };
    let remaining = TextEdit::new(range.clone(), "", 0..0).applied_to(text);
    let cursor = line_start(&remaining, range.start.min(remaining.len()));
    TextEdit::new(range, "", cursor..cursor)
}

/// Where the line before the one starting at `start` ends; `start` itself on the first line.
fn end_of_line_before(text: &str, start: usize) -> usize {
    match start.checked_sub(1) {
        Some(end) => line_end(text, line_start(text, end)),
        None => start,
    }
}
