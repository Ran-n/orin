// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/12 10:31:30.704087
//+ Revised: 	2026/11/26 15:30:43.585538
// -----------------------------------------------------------------------------

//! Syntax highlighting with the Sublime/TextMate grammars VS Code-style highlighting is built on.
//!
//! Grammar scopes are mapped to a small set of token kinds that every theme colours, much as VS
//! Code themes colour scopes. Highlighting is incremental: each line keeps the parser state it
//! ends in, so an edit re-highlights from the changed line, and only down to the last line shown.

mod parse;
mod rules;
#[cfg(test)]
mod tests;
mod warm;

pub use parse::MAX_LINE;
pub use warm::warm;

use rules::syntaxes;
use std::{ops::Range, path::Path};
use syntect::parsing::{ParseState, ScopeStack, SyntaxReference};

/// The name of the grammar that colours nothing.
const PLAIN_TEXT: &str = "Plain Text";

/// What a span of code is, for colouring.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Token {
    Comment,
    String,
    Keyword,
    Number,
    Constant,
    Function,
    Type,
    Variable,
    Operator,
    Tag,
    Attribute,
    Heading,
    Link,
}

/// One highlighted line: token spans in byte offsets, plus the parser state at its end.
struct Line {
    text: String,
    end: (ParseState, ScopeStack),
    tokens: Vec<(Range<usize>, Token)>,
}

pub struct Highlighter {
    syntax: &'static SyntaxReference,
    lines: Vec<Line>,
    /// The grammar failed on a line: it and the lines after it are shown plain.
    failed: bool,
    /// The line it failed on; an edit there, or before it, tries again.
    failed_at: Option<usize>,
}

impl Highlighter {
    /// A highlighter for the language of `path`, if a grammar knows its extension or name.
    pub fn for_path(path: &Path) -> Option<Self> {
        let set = syntaxes();
        let by_extension = path
            .extension()
            .and_then(|extension| extension.to_str())
            .and_then(|extension| set.find_syntax_by_extension(extension));
        let by_name = path
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(|name| set.find_syntax_by_extension(name));
        by_extension.or(by_name).and_then(Self::with)
    }

    /// A highlighter for a fenced code block's language word, such as `rust` or `py`.
    pub fn for_language(language: &str) -> Option<Self> {
        let set = syntaxes();
        let word = language.split_whitespace().next()?;
        set.find_syntax_by_token(word).and_then(Self::with)
    }

    fn with(syntax: &'static SyntaxReference) -> Option<Self> {
        // Plain text has no grammar worth running.
        (syntax.name != PLAIN_TEXT).then_some(Self {
            syntax,
            lines: Vec::new(),
            failed: false,
            failed_at: None,
        })
    }

    pub fn language(&self) -> &str {
        &self.syntax.name
    }

    /// Token spans for each of `lines[..=last]` (fewer if there are fewer lines). Lines
    /// unchanged since the previous call, and everything before them, are reused.
    pub fn highlight(&mut self, lines: &[&str], last: usize) -> Vec<&[(Range<usize>, Token)]> {
        let valid = self
            .lines
            .iter()
            .zip(lines)
            .take_while(|(cached, line)| cached.text == **line)
            .count();
        self.lines.truncate(valid);
        if self.failed_at.is_some_and(|at| at >= valid) {
            self.failed = false;
            self.failed_at = None;
        }
        let wanted = last.saturating_add(1).min(lines.len());
        for line in lines.iter().take(wanted).skip(self.lines.len()) {
            let start = self.lines.last().map_or_else(
                || (ParseState::new(self.syntax), ScopeStack::new()),
                |previous| previous.end.clone(),
            );
            let parsed = self.parse(line, start);
            if self.failed && self.failed_at.is_none() {
                self.failed_at = Some(self.lines.len());
            }
            self.lines.push(parsed);
        }
        self.lines
            .iter()
            .take(wanted)
            .map(|line| line.tokens.as_slice())
            .collect()
    }
}
