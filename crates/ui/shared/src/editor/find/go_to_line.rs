// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:51.940696
//+ Revised: 	2026/11/24 07:49:08.554558
// -----------------------------------------------------------------------------

//! Ctrl+G: move the caret to the start of a line typed in the bar.

use crate::editor::TextEditor;
use gpui::{Context, Window};
use orin_editor::line_start;

impl TextEditor {
    /// Go to line: the start of the 1-based line typed in the bar, clamped to the last line. What
    /// was typed that is no number keeps the bar open and says so.
    pub fn go_to_line(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(typed) = self.query_text(cx) else {
            return;
        };
        let Some(line) = parse_line(&typed) else {
            self.error = Some(format!(
                "Type a line number from 1 to {}.",
                self.line_count()
            ));
            cx.notify();
            return;
        };
        let position = offset_of_line(self.buffer().text(), line);
        self.anchor = position;
        self.select(position..position, cx);
        self.close_find(window, cx);
    }
}

/// The line number typed in the bar, when it is one.
fn parse_line(typed: &str) -> Option<usize> {
    typed.trim().parse().ok()
}

/// The offset where 1-based `line` starts; the last line's start past the end.
fn offset_of_line(text: &str, line: usize) -> usize {
    match line.checked_sub(2) {
        None => 0,
        Some(breaks) => text
            .match_indices('\n')
            .nth(breaks)
            .map_or_else(|| line_start(text, text.len()), |(index, _)| index + 1),
    }
}

#[cfg(test)]
mod tests {
    use super::{offset_of_line, parse_line};

    #[test]
    fn regression_a_typed_word_is_not_a_line_number() {
        // Enter closed the bar without a word, so the mistake looked like a jump that did nothing.
        assert_eq!(parse_line(" 12 "), Some(12));
        assert_eq!(parse_line("twelve"), None);
        assert_eq!(parse_line(""), None);
    }

    #[test]
    fn unit_line_numbers_are_one_based_and_clamped() {
        let text = "a\nbb\nccc";
        assert_eq!(offset_of_line(text, 1), 0);
        assert_eq!(offset_of_line(text, 0), 0);
        assert_eq!(offset_of_line(text, 2), 2);
        assert_eq!(offset_of_line(text, 3), 5);
        assert_eq!(offset_of_line(text, 99), 5);
        assert_eq!(offset_of_line("", 4), 0);
    }
}
