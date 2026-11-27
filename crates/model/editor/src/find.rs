// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:50.067964
//+ Revised: 	2026/11/24 07:47:44.459226
// -----------------------------------------------------------------------------

//! Find and replace in one file: every match of a query, with or without case, and replacing them
//! all as one change.

use crate::TextEdit;
use std::ops::Range;

/// Whether a search tells upper and lower case apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    /// Letters match only in the same case.
    Sensitive,
    /// Letters match whatever their case (Unicode-aware, character by character).
    Insensitive,
}

/// The non-overlapping matches of `query` in `text`, in order.
pub fn matches(text: &str, query: &str, case: Case) -> Vec<Range<usize>> {
    if query.is_empty() {
        return Vec::new();
    }
    match case {
        Case::Sensitive => exact_matches(text, query),
        Case::Insensitive => caseless_matches(text, query),
    }
}

fn exact_matches(text: &str, query: &str) -> Vec<Range<usize>> {
    text.match_indices(query)
        .map(|(start, found)| start..start + found.len())
        .collect()
}

/// Scan forward one character at a time, so every match starts on a character boundary.
fn caseless_matches(text: &str, query: &str) -> Vec<Range<usize>> {
    let mut found = Vec::new();
    let mut start = 0;
    while start < text.len() {
        start += match match_at(&text[start..], query) {
            Some(length) => {
                found.push(start..start + length);
                length
            }
            None => text[start..].chars().next().map_or(1, char::len_utf8),
        };
    }
    found
}

/// The byte length of `query` at the start of `text`, ignoring case; `None` if it isn't there.
fn match_at(text: &str, query: &str) -> Option<usize> {
    let mut chars = text.char_indices();
    for wanted in query.chars() {
        let (_, found) = chars.next()?;
        if !found.to_lowercase().eq(wanted.to_lowercase()) {
            return None;
        }
    }
    Some(chars.next().map_or(text.len(), |(index, _)| index))
}

/// Replace every range in `found` with `replacement` as one change; the cursor ends after the
/// last replacement. `None` when there is nothing to replace, or `found` was found in another text
/// (a range past its end, inside a character, or out of order).
pub fn replace_all(text: &str, found: &[Range<usize>], replacement: &str) -> Option<TextEdit> {
    let span = found.first()?.start..found.last()?.end;
    let mut replaced = String::with_capacity(span.len());
    let mut copied = span.start;
    for range in found {
        text.get(range.clone())?;
        replaced.push_str(text.get(copied..range.start)?);
        replaced.push_str(replacement);
        copied = range.end;
    }
    let cursor = span.start + replaced.len();
    Some(TextEdit::new(span, replaced, cursor..cursor))
}
