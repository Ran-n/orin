// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:49.988059
//+ Revised: 	2026/11/18 13:03:49.983066
// -----------------------------------------------------------------------------

//! Auto-closing pairs: typing an opener inserts its closer, typing the closer over it steps over,
//! Backspace between an empty pair deletes both, and a selection is wrapped instead.

use crate::TextEdit;
use std::ops::Range;

const PAIRS: [(char, char); 6] = [
    ('(', ')'),
    ('[', ']'),
    ('{', '}'),
    ('"', '"'),
    ('\'', '\''),
    ('`', '`'),
];

fn closer_of(opener: char) -> Option<char> {
    PAIRS
        .iter()
        .find(|(open, _)| *open == opener)
        .map(|(_, close)| *close)
}

fn is_quote(character: char) -> bool {
    matches!(character, '"' | '\'' | '`')
}

fn is_word(character: Option<char>) -> bool {
    character.is_some_and(|character| character.is_alphanumeric() || character == '_')
}

/// Typing `typed` over `selection`: wrap the selection, or insert the pair with the cursor
/// between. `None` when it should be typed alone (not an opener, or next to a word).
pub fn auto_close(text: &str, selection: &Range<usize>, typed: char) -> Option<TextEdit> {
    let close = closer_of(typed)?;
    if !selection.is_empty() {
        return Some(wrap_selection(
            &text[selection.clone()],
            selection,
            typed,
            close,
        ));
    }
    if pair_is_blocked(text, selection.start, selection.end, typed) {
        return None;
    }
    let cursor = selection.start + typed.len_utf8();
    Some(TextEdit::new(
        selection.clone(),
        format!("{typed}{close}"),
        cursor..cursor,
    ))
}

/// The selected text keeps its place between the pair, and stays selected.
fn wrap_selection(inner: &str, selection: &Range<usize>, typed: char, close: char) -> TextEdit {
    let start = selection.start + typed.len_utf8();
    TextEdit::new(
        selection.clone(),
        format!("{typed}{inner}{close}"),
        start..start + inner.len(),
    )
}

/// A pair is not inserted next to a word, nor a quote after one, where it would be typed alone.
fn pair_is_blocked(text: &str, start: usize, end: usize, typed: char) -> bool {
    let before = text[..start].chars().next_back();
    let after = text[end..].chars().next();
    is_word(after) || (is_quote(typed) && is_word(before))
}

/// Typing the closer `typed` at `position` when it is already there: step over it.
pub fn step_over(text: &str, position: usize, typed: char) -> Option<usize> {
    let is_closer = PAIRS.iter().any(|(_, close)| *close == typed);
    (is_closer && text[position..].starts_with(typed)).then(|| position + typed.len_utf8())
}

/// Backspace at `position` between an empty pair such as `(|)`: delete both.
pub fn delete_pair(text: &str, position: usize) -> Option<TextEdit> {
    let before = text[..position].chars().next_back()?;
    let after = text[position..].chars().next()?;
    (closer_of(before) == Some(after)).then(|| {
        let start = position - before.len_utf8();
        TextEdit::new(start..position + after.len_utf8(), "", start..start)
    })
}
