// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:49.700480
//+ Revised: 	2026/11/25 19:50:52.958517
// -----------------------------------------------------------------------------

//! Where lines start and end, smart Home, and the whole lines a selection touches. Lines end at
//! `\n`; a `\r` before it belongs to the line ending, so CRLF files keep their endings.

use std::ops::Range;

pub fn line_start(text: &str, position: usize) -> usize {
    text[..position].rfind('\n').map_or(0, |index| index + 1)
}

/// The end of the line's text, before its `\r\n` or `\n`.
pub fn line_end(text: &str, position: usize) -> usize {
    let end = text[position..]
        .find('\n')
        .map_or(text.len(), |index| position + index);
    let crlf = end > 0 && end < text.len() && text.as_bytes()[end - 1] == b'\r';
    if crlf { end - 1 } else { end }
}

/// The start of the line after the one ending at `end`, if there is one.
pub(crate) fn next_line(text: &str, end: usize) -> Option<usize> {
    let rest = &text[end..];
    if rest.starts_with("\r\n") {
        Some(end + 2)
    } else if rest.starts_with('\n') {
        Some(end + 1)
    } else {
        None
    }
}

/// The line ending a text uses, from its first line break: what every new line in it gets.
pub fn line_ending(text: &str) -> &'static str {
    match text.find('\n') {
        Some(index) if index > 0 && text.as_bytes()[index - 1] == b'\r' => "\r\n",
        _ => "\n",
    }
}

/// The spaces and tabs `line` starts with.
pub(crate) fn indentation(line: &str) -> &str {
    &line[..line.len() - line.trim_start_matches([' ', '\t']).len()]
}

/// Home: the first non-blank character, or the line's start when already there.
pub fn smart_home(text: &str, position: usize) -> usize {
    let start = line_start(text, position);
    let first = start + indentation(&text[start..line_end(text, start)]).len();
    if position == first { start } else { first }
}

/// The whole lines `selection` touches, from the first's start to the last's end (its line ending
/// excluded). A selection ending at the start of a line leaves that line out, as VS Code does.
pub fn line_range_of(text: &str, selection: &Range<usize>) -> Range<usize> {
    let mut last = selection.end;
    if selection.end > selection.start && line_start(text, last) == last {
        last -= 1;
    }
    line_start(text, selection.start)..line_end(text, last.max(selection.start))
}

/// The starts of the lines in `block`.
pub(crate) fn line_starts(text: &str, block: &Range<usize>) -> Vec<usize> {
    let mut starts = vec![block.start];
    starts.extend(
        text[block.clone()]
            .match_indices('\n')
            .map(|(index, _)| block.start + index + 1),
    );
    starts
}

/// Rebuild the lines of `block`, each changed by `change`, keeping the line endings.
pub(crate) fn map_lines(
    text: &str,
    block: &Range<usize>,
    change: impl Fn(&str) -> String,
) -> String {
    text[block.clone()]
        .split('\n')
        .map(|line| match line.strip_suffix('\r') {
            Some(content) => format!("{}\r", change(content)),
            None => change(line),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub(crate) fn shifted(selection: &Range<usize>, by: isize) -> Range<usize> {
    let shift = |offset: usize| offset.saturating_add_signed(by);
    shift(selection.start)..shift(selection.end)
}
