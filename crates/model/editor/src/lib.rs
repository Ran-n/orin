// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 17:34:17.204211
//+ Revised: 	2026/11/25 19:50:52.903909
// -----------------------------------------------------------------------------

//! Unicode-safe edit buffers, explicit document save checkpoints, and the editing commands a
//! programmer expects (words, lines, indentation, comments, pairs, find), each one change.

mod brackets;
mod buffer;
mod comments;
mod document;
mod find;
mod history;
mod indent;
mod line_edits;
mod lines;
mod offsets;
mod pairs;
#[cfg(test)]
mod tests;
mod text_edit;
mod words;

pub use brackets::matching_bracket;
pub use buffer::EditorBuffer;
pub use comments::{CommentToken, comment_token, toggle_comment};
pub use document::EditorDocument;
pub use find::{Case, matches, replace_all};
pub use indent::{indent_lines, indent_unit, new_line_indent, outdent_lines};
pub use line_edits::{LineDirection, copy_lines, delete_lines, move_lines};
pub use lines::{line_end, line_ending, line_range_of, line_start, smart_home};
pub use offsets::{byte_to_utf16, utf16_to_byte};
pub use pairs::{auto_close, delete_pair, step_over};
pub use text_edit::TextEdit;
pub use words::{word_at, word_left, word_right};

#[derive(Clone, Debug, thiserror::Error, PartialEq, Eq)]
pub enum EditorError {
    /// The change or its selection isn't an ordered range of characters in the text.
    #[error("The selection does not lie on UTF-8 character boundaries")]
    InvalidRange,
    /// The only refusal that is about how long the text gets.
    #[error("The edited document exceeds the 1 MiB editing limit")]
    TooLarge,
    #[error("The save acknowledgement belongs to a different document")]
    WrongDocument,
}
