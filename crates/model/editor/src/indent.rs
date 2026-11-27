// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:49.844178
//+ Revised: 	2026/11/17 22:27:49.844178
// -----------------------------------------------------------------------------

//! Indentation: the file's level (four spaces, or a tab), indenting and outdenting the selected
//! lines, and the indent Enter gives a new line.

use crate::{
    TextEdit,
    lines::{indentation, line_end, line_range_of, line_start, line_starts, map_lines},
};
use std::ops::Range;

/// Openers after which Enter indents the new line one more level.
const OPENERS: [char; 4] = ['{', '(', '[', ':'];
const SPACES: &str = "    ";

/// One level of indentation: a tab in a file whose indented lines mostly start with tabs.
pub fn indent_unit(text: &str) -> &'static str {
    let (tabs, spaces) =
        text.lines()
            .fold((0, 0), |(tabs, spaces), line| match line.chars().next() {
                Some('\t') => (tabs + 1, spaces),
                Some(' ') => (tabs, spaces + 1),
                _ => (tabs, spaces),
            });
    if tabs > spaces { "\t" } else { SPACES }
}

/// Tab with a multi-line selection: indent every selected line by `unit`.
pub fn indent_lines(text: &str, selection: &Range<usize>, unit: &str) -> TextEdit {
    let block = line_range_of(text, selection);
    let lines = line_starts(text, &block).len();
    let replaced = map_lines(text, &block, |line| format!("{unit}{line}"));
    let start = selection.start + unit.len();
    let end = selection.end + unit.len() * lines;
    TextEdit::new(block, replaced, start..end)
}

/// Shift+Tab: outdent the selected lines (or the current one) by one level.
pub fn outdent_lines(text: &str, selection: &Range<usize>) -> TextEdit {
    let block = line_range_of(text, selection);
    let replaced = map_lines(text, &block, |line| line[outdent_width(line)..].to_owned());
    let starts = line_starts(text, &block);
    let removed_before = |offset: usize| -> usize {
        starts
            .iter()
            .filter(|start| **start <= offset)
            .map(|start| outdent_width(&text[*start..line_end(text, *start)]).min(offset - start))
            .sum()
    };
    let start = selection.start - removed_before(selection.start);
    let end = selection.end - removed_before(selection.end);
    TextEdit::new(block, replaced, start..end)
}

/// How much of `line`'s start one outdent removes: a tab, or up to four spaces.
fn outdent_width(line: &str) -> usize {
    if line.starts_with('\t') {
        return 1;
    }
    let spaces = line.len() - line.trim_start_matches(' ').len();
    spaces.min(SPACES.len())
}

/// Enter at `position`: the new line keeps the current line's indentation, plus `unit` after an
/// opening bracket or a colon.
pub fn new_line_indent(text: &str, position: usize, unit: &str) -> String {
    let before = &text[line_start(text, position)..position];
    let indent = indentation(before);
    if before.trim_end().ends_with(OPENERS) {
        format!("{indent}{unit}")
    } else {
        indent.to_owned()
    }
}
