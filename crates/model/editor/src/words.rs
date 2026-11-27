// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:49.629390
//+ Revised: 	2026/11/18 13:03:50.315531
// -----------------------------------------------------------------------------

//! Word movement as VS Code does it: letters, digits and `_` form words, a run of punctuation is
//! one word, and whitespace (newlines included) is skipped.

use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
    Word,
    Punctuation,
    Space,
}

fn class(character: char) -> Class {
    if character.is_alphanumeric() || character == '_' {
        Class::Word
    } else if character.is_whitespace() {
        Class::Space
    } else {
        Class::Punctuation
    }
}

/// Where Ctrl+← lands from `position`: the start of the word before it.
pub fn word_left(text: &str, position: usize) -> usize {
    let mut chars = text[..position].char_indices().rev().peekable();
    while chars
        .next_if(|(_, character)| class(*character) == Class::Space)
        .is_some()
    {}
    let Some(&(_, first)) = chars.peek() else {
        return 0;
    };
    let run = class(first);
    let mut start = position;
    while let Some((index, _)) = chars.next_if(|(_, character)| class(*character) == run) {
        start = index;
    }
    start.min(position)
}

/// Where Ctrl+→ lands from `position`: the end of the word after it.
pub fn word_right(text: &str, position: usize) -> usize {
    let rest = &text[position..];
    let mut chars = rest.char_indices().peekable();
    while chars
        .next_if(|(_, character)| class(*character) == Class::Space)
        .is_some()
    {}
    let Some(&(_, first)) = chars.peek() else {
        return text.len();
    };
    let run = class(first);
    while chars
        .next_if(|(_, character)| class(*character) == run)
        .is_some()
    {}
    chars
        .peek()
        .map_or(text.len(), |(index, _)| position + index)
}

/// The run under `position` (the one before it at the end of a run), for a double click.
pub fn word_at(text: &str, position: usize) -> Range<usize> {
    let Some(run) = run_at(text, position) else {
        return position..position;
    };
    let start = run_start(text, position, run);
    let end = run_end(text, position, run);
    start..end
}

/// The class of the run a double click at `position` picks: the character after it, unless that
/// is whitespace and there is a character before it.
fn run_at(text: &str, position: usize) -> Option<Class> {
    let after = text[position..].chars().next();
    let before = text[..position].chars().next_back();
    after
        .filter(|c| class(*c) != Class::Space || before.is_none())
        .or(before)
        .map(class)
}

fn run_start(text: &str, position: usize, run: Class) -> usize {
    text[..position]
        .char_indices()
        .rev()
        .take_while(|(_, character)| class(*character) == run)
        .last()
        .map_or(position, |(index, _)| index)
}

fn run_end(text: &str, position: usize, run: Class) -> usize {
    text[position..]
        .char_indices()
        .find(|(_, character)| class(*character) != run)
        .map_or(text.len(), |(index, _)| position + index)
}
