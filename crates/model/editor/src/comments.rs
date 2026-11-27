// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:49.913346
//+ Revised: 	2026/11/26 15:30:43.027586
// -----------------------------------------------------------------------------

//! Ctrl+/: toggle a line comment with the language's token. A block whose non-blank lines are all
//! commented is uncommented; otherwise every non-blank line is commented at the block's smallest
//! indentation, as VS Code does.

use crate::{
    TextEdit,
    lines::{indentation, line_range_of, map_lines},
};
use std::ops::Range;

/// How a language comments a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommentToken {
    /// A token before the line, such as `//`.
    Line(&'static str),
    /// Tokens around the line, such as `<!--` and `-->`.
    Wrap(&'static str, &'static str),
}

/// Languages (as the highlighter names them) and file extensions, by comment token.
const TOKENS: [(CommentToken, &[&str]); 4] = [
    (
        CommentToken::Line("//"),
        &[
            "rust",
            "rs",
            "javascript",
            "js",
            "mjs",
            "jsx",
            "typescript",
            "ts",
            "tsx",
            "c",
            "h",
            "c++",
            "cpp",
            "cc",
            "hpp",
            "go",
            "java",
        ],
    ),
    (
        CommentToken::Line("#"),
        &[
            "python",
            "py",
            "toml",
            "yaml",
            "yml",
            "shell",
            "sh",
            "bash",
            "bourne again shell (bash)",
            "powershell",
            "ps1",
        ],
    ),
    (CommentToken::Line("--"), &["sql", "lua"]),
    (
        CommentToken::Wrap("<!--", "-->"),
        &["markdown", "md", "html", "htm"],
    ),
];

/// The comment token for a language name or a file extension; `None` for languages Orin doesn't
/// know, where Ctrl+/ does nothing.
pub fn comment_token(language: &str) -> Option<CommentToken> {
    let key = language.trim().to_lowercase();
    TOKENS
        .iter()
        .find(|(_, names)| names.contains(&key.as_str()))
        .map(|(token, _)| *token)
}

/// Comment or uncomment the lines `selection` touches.
pub fn toggle_comment(text: &str, selection: &Range<usize>, token: CommentToken) -> TextEdit {
    let block = line_range_of(text, selection);
    let toggle = block_toggle(&text[block.clone()], token);
    let replaced = map_lines(text, &block, |line| toggle_line(line, toggle, token));
    let toggled = ToggledBlock {
        start: block.start,
        before: &text[block.clone()],
        after: &replaced,
    };
    // A caret before where the token goes or went keeps its place.
    let column = selection.start.saturating_sub(block.start);
    let shift = if column < token_column(&toggled, toggle) {
        0
    } else {
        opening_shift(&toggled, toggle, token)
    };
    let selection = toggled_selection(selection, &toggled, shift);
    TextEdit::new(block, replaced, selection)
}

/// What toggling does to every non-blank line of a block.
#[derive(Clone, Copy, Debug)]
enum Toggle {
    Uncomment,
    /// Comment each line at this indentation.
    Comment {
        depth: usize,
    },
}

/// A block's lines before and after the toggle, and where the block starts in the text.
struct ToggledBlock<'a> {
    start: usize,
    before: &'a str,
    after: &'a str,
}

/// Uncomment a fully commented block; otherwise comment it at its smallest indentation.
fn block_toggle(block: &str, token: CommentToken) -> Toggle {
    if block_is_commented(block, token) {
        Toggle::Uncomment
    } else {
        Toggle::Comment {
            depth: block_depth(block),
        }
    }
}

/// The block's lines with text; blank lines neither decide nor get a comment.
fn filled_lines(block: &str) -> impl Iterator<Item = &str> {
    block.lines().filter(|line| !line.trim().is_empty())
}

/// A block is uncommented only when it has text and every non-blank line is commented.
fn block_is_commented(block: &str, token: CommentToken) -> bool {
    let mut filled = filled_lines(block).peekable();
    filled.peek().is_some() && filled.all(|line| is_commented(line, token))
}

/// The smallest indentation among the block's non-blank lines, where commenting starts.
fn block_depth(block: &str) -> usize {
    filled_lines(block)
        .map(|line| indentation(line).len())
        .min()
        .unwrap_or(0)
}

fn toggle_line(line: &str, toggle: Toggle, token: CommentToken) -> String {
    if line.trim().is_empty() {
        return line.to_owned();
    }
    match toggle {
        Toggle::Uncomment => uncomment(line, token),
        Toggle::Comment { depth } => comment(line, depth, token),
    }
}

/// An empty selection moves by `shift`, staying in its line; otherwise the whole block is selected.
fn toggled_selection(selection: &Range<usize>, block: &ToggledBlock, shift: isize) -> Range<usize> {
    let end = block.start + block.after.len();
    if !selection.is_empty() {
        return block.start..end;
    }
    // A cursor in a removed token would otherwise leave the line.
    let at = selection
        .start
        .saturating_add_signed(shift)
        .clamp(block.start, end);
    at..at
}

/// How far toggling moves a line's own text: by the opening token it adds or removes. A cursor
/// keeps its place in that text.
fn opening_shift(block: &ToggledBlock, toggle: Toggle, token: CommentToken) -> isize {
    if block.before == block.after {
        return 0;
    }
    match toggle {
        Toggle::Uncomment => -(opening_width(block.before, token) as isize),
        Toggle::Comment { .. } => opening_width(block.after, token) as isize,
    }
}

/// Where in its line the opening token goes in, or was taken out.
fn token_column(block: &ToggledBlock, toggle: Toggle) -> usize {
    match toggle {
        Toggle::Comment { depth } => depth,
        Toggle::Uncomment => indentation(block.before).len(),
    }
}

/// How long a commented line's opening token is with its space; 0 when it isn't commented.
fn opening_width(line: &str, token: CommentToken) -> usize {
    let opening = match token {
        CommentToken::Line(start) | CommentToken::Wrap(start, _) => start,
    };
    match line[indentation(line).len()..].strip_prefix(opening) {
        Some(after) if is_commented(line, token) => {
            opening.len() + usize::from(after.starts_with(' '))
        }
        _ => 0,
    }
}

fn is_commented(line: &str, token: CommentToken) -> bool {
    let content = line.trim();
    match token {
        CommentToken::Line(start) => content.starts_with(start),
        CommentToken::Wrap(start, end) => content.starts_with(start) && content.ends_with(end),
    }
}

fn comment(line: &str, depth: usize, token: CommentToken) -> String {
    let (indent, content) = line.split_at(depth);
    match token {
        CommentToken::Line(start) => format!("{indent}{start} {content}"),
        CommentToken::Wrap(start, end) => format!("{indent}{start} {content} {end}"),
    }
}

fn uncomment(line: &str, token: CommentToken) -> String {
    let indent = indentation(line);
    let content = &line[indent.len()..];
    let inner = match token {
        CommentToken::Line(start) => content.strip_prefix(start).unwrap_or(content),
        CommentToken::Wrap(start, end) => content
            .strip_prefix(start)
            .and_then(|rest| rest.trim_end().strip_suffix(end))
            .map_or(content, |inner| inner.strip_suffix(' ').unwrap_or(inner)),
    };
    format!("{indent}{}", inner.strip_prefix(' ').unwrap_or(inner))
}
