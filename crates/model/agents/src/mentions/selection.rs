/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:44:46.814257
+ Revised: 	2026/12/27 03:44:46.814257
*/

//! Lines of a file sent with a message: named in a mention's `#5-10` suffix, embedded as an ACP
//! `resource` block for an agent that takes embedded context, or quoted in a text block for one
//! that doesn't.

use crate::texts::conversation as texts;
use serde_json::{Value, json};

/// The longest selection sent with a message; a longer one goes as its line numbers only.
pub const MAX_SELECTION_BYTES: usize = 64 * 1_024;

/// A range of lines, counted from 1, `first` to `last` included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lines {
    pub first: usize,
    pub last: usize,
}

impl Lines {
    /// `None` unless `first` is a line (from 1) no later than `last`.
    pub fn new(first: usize, last: usize) -> Option<Self> {
        (first >= 1 && first <= last).then_some(Self { first, last })
    }

    /// What a mention adds after the path: `#5-10`, or `#5` for one line.
    pub fn suffix(self) -> String {
        if self.first == self.last {
            format!("#{}", self.first)
        } else {
            format!("#{}-{}", self.first, self.last)
        }
    }

    /// The `file:` URL's fragment: `#L5-10`, or `#L5` for one line.
    pub fn fragment(self) -> String {
        if self.first == self.last {
            format!("#L{}", self.first)
        } else {
            format!("#L{}-{}", self.first, self.last)
        }
    }

    /// How the message box names them: "lines 5–10", or "line 5".
    pub fn label(self) -> String {
        if self.first == self.last {
            texts::line(self.first)
        } else {
            texts::lines(self.first, self.last)
        }
    }

    /// How a message names them to an agent, which is told in English whatever the screen speaks.
    fn named_to_agent(self) -> String {
        if self.first == self.last {
            format!("line {}", self.first)
        } else {
            format!("lines {}–{}", self.first, self.last)
        }
    }
}

/// `name` without a `#5-10` (or `#5`) line suffix, and the lines it names. A suffix that names no
/// lines, such as `#10-5` or `#0`, stays part of the name.
pub fn split_lines(name: &str) -> (&str, Option<Lines>) {
    let Some((path, suffix)) = name.rsplit_once('#') else {
        return (name, None);
    };
    let (first, last) = suffix.split_once('-').unwrap_or((suffix, suffix));
    let number = |text: &str| {
        (!text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit()))
            .then(|| text.parse::<usize>().ok())
            .flatten()
    };
    match number(first)
        .zip(number(last))
        .and_then(|(a, b)| Lines::new(a, b))
    {
        Some(lines) if !path.is_empty() => (path, Some(lines)),
        _ => (name, None),
    }
}

/// Text of a file the agent gets whole in the message, as an ACP embedded `resource`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmbeddedText {
    /// The file's URL with the lines' fragment, `file:///…/app.rs#L5-10`.
    pub uri: String,
    pub text: String,
}

impl EmbeddedText {
    /// The ACP content block that carries it.
    pub fn content_block(&self) -> Value {
        json!({"type":"resource","resource":{"uri":self.uri,"mimeType":"text/plain","text":self.text}})
    }
}

/// Lines selected in an open file, as they go with a message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectedLines {
    /// The file's path relative to the project, with forward slashes.
    pub name: String,
    pub lines: Lines,
    pub text: String,
}

impl SelectedLines {
    /// The mention that names them: `src/app.rs#5-10`.
    pub fn mention(&self) -> String {
        format!("{}{}", self.name, self.lines.suffix())
    }

    /// The text block for an agent that takes no embedded context: "Selected lines 5–10 of
    /// src/app.rs:", then the text in a fenced block whose fence no line of it can close.
    pub fn quoted(&self) -> String {
        let fence = "`".repeat(longest_backtick_run(&self.text).max(2) + 1);
        let end = if self.text.ends_with('\n') { "" } else { "\n" };
        format!(
            "Selected {} of {}:\n\n{fence}\n{}{end}{fence}",
            self.lines.named_to_agent(),
            self.name,
            self.text
        )
    }
}

fn longest_backtick_run(text: &str) -> usize {
    text.split(|character| character != '`')
        .map(str::len)
        .max()
        .unwrap_or(0)
}
