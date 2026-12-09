// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 16:03:24.638358
//+ Revised: 	2026/11/29 03:04:32.969632
// -----------------------------------------------------------------------------

//! What a tool call's IN and OUT rows say: the command or input it ran with, and what came back,
//! collapsed to its first lines until clicked.

use super::command::command_text;
use orin_agents::ToolCall;
use serde_json::Value;
use std::path::Path;

/// Input or output past this many lines is hidden until its row is opened: the extension for
/// VS Code clips a row to 60 px, four lines of the code font.
pub const COLLAPSED_LINES: usize = 4;
/// So is output past this many characters: one long line of JSON would fill the window.
pub const COLLAPSED_CHARS: usize = 600;

/// Fields that hold the output worth showing, best first.
const OUTPUT_FIELDS: [&str; 4] = ["output", "stdout", "result", "content"];
/// Where a command says what went wrong, shown after its output.
const ERROR_FIELD: &str = "stderr";
/// The block of an output made of several, as ACP and the agents' own tools write them.
const TEXT_FIELD: &str = "text";

/// A JSON value as one would read it: a string as it is, a list of texts a line each, anything
/// else as compact JSON.
fn readable(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Array(items) => block_texts(items).unwrap_or_else(|| value.to_string()),
        other => other.to_string(),
    }
}

/// The text of each of `items`, when they are all texts or blocks that hold one.
fn block_texts(items: &[Value]) -> Option<String> {
    let texts: Option<Vec<&str>> = items
        .iter()
        .map(|item| item.as_str().or_else(|| item[TEXT_FIELD].as_str()))
        .collect();
    texts.map(|texts| texts.join("\n"))
}

/// `value`'s field `name` as text, when it says anything.
fn said(value: &Value, name: &str) -> Option<String> {
    let text = value.get(name).filter(|field| !field.is_null())?;
    Some(readable(text)).filter(|text| !text.trim().is_empty())
}

/// The command or input the tool ran with, when the agent sent one, with the paths of the project
/// at `root` relative to it. A command is shown as it runs: it may run in another folder, and the
/// approval request beside it names it whole.
pub fn tool_input(tool: &ToolCall, root: &Path) -> Option<String> {
    let input = tool.raw_input.as_ref().filter(|value| !value.is_null())?;
    command_text(input).or_else(|| other_input(input).map(|text| relative_to(&text, root)))
}

/// What a tool that runs no command took, when it says anything.
fn other_input(input: &Value) -> Option<String> {
    let text = searched(input)
        .or_else(|| said(input, "path"))
        .unwrap_or_else(|| readable(input));
    (!text.trim().is_empty() && text != "{}").then_some(text)
}

/// What a search looks for, and where when it says.
fn searched(input: &Value) -> Option<String> {
    let pattern = said(input, "pattern")?;
    Some(match said(input, "path") {
        Some(path) => format!("{pattern} in {path}"),
        None => pattern,
    })
}

/// What came back: the raw output, or else the text the agent showed for the call.
pub fn tool_output(tool: &ToolCall) -> Option<String> {
    tool.raw_output
        .as_ref()
        .and_then(raw_output_text)
        .or_else(|| Some(tool.content.join("\n")))
        .map(|text| text.trim_end().to_owned())
        .filter(|text| !text.trim().is_empty())
}

/// The raw output's own text, with what it says went wrong; the whole value when it has neither
/// kind of field, and nothing when they are all empty.
fn raw_output_text(output: &Value) -> Option<String> {
    let said_fields: Vec<String> = OUTPUT_FIELDS
        .iter()
        .find_map(|field| said(output, field))
        .into_iter()
        .chain(said(output, ERROR_FIELD))
        .collect();
    if !said_fields.is_empty() {
        return Some(said_fields.join("\n"));
    }
    let known = OUTPUT_FIELDS.iter().chain([&ERROR_FIELD]);
    let only_empty_fields = known.into_iter().any(|field| output.get(*field).is_some());
    (!output.is_null() && !only_empty_fields).then(|| readable(output))
}

/// What a path may be written in.
const QUOTES: [char; 3] = ['"', '\'', '`'];

/// `text` with the project folder left out of the paths inside it, as the rest of the
/// conversation shows them (the agent may write it with or without Windows' `\\?\` prefix).
pub fn relative_to(text: &str, root: &Path) -> String {
    let root = root.to_string_lossy();
    let plain = root.strip_prefix(r"\\?\").unwrap_or(&root);
    if plain.is_empty() {
        return text.to_owned();
    }
    let mut text = text.to_owned();
    for folder in [root.as_ref(), plain] {
        for separator in ['\\', '/'] {
            text = without_folder(&text, &format!("{folder}{separator}"));
        }
    }
    text
}

/// `text` without `folder` where it starts a longer path: in the middle of one, or with nothing
/// after it, leaving it out would name something else.
fn without_folder(text: &str, folder: &str) -> String {
    let mut shown = String::with_capacity(text.len());
    let mut from = 0;
    for (at, found) in text.match_indices(folder) {
        let end = at + found.len();
        if starts_path(&text[..at]) && text[end..].starts_with(in_path) {
            shown.push_str(&text[from..at]);
            from = end;
        }
    }
    shown + &text[from..]
}

/// Whether a path can start after `before`: at the start, after a space or a sign that ends what
/// comes before, or inside a quote opened there.
fn starts_path(before: &str) -> bool {
    let outside = before.strip_suffix(QUOTES).unwrap_or(before);
    outside
        .chars()
        .next_back()
        .is_none_or(|last| last.is_whitespace() || "=(:[{,".contains(last))
}

/// Whether a path goes on with `next`, rather than ending or matching several files.
fn in_path(next: char) -> bool {
    !next.is_whitespace() && !QUOTES.contains(&next) && !r"\/*?)]};&|<>,:=".contains(next)
}

/// Whether an output shows only its first lines or all of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fold {
    Collapsed,
    Expanded,
}

/// What a collapsed output leaves out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hidden {
    Nothing,
    Lines(usize),
    /// The rest of a line too long to show whole.
    Text,
}

impl Hidden {
    /// What to say under the output, when anything is hidden.
    pub fn note(self) -> Option<String> {
        match self {
            Self::Nothing => None,
            Self::Lines(1) => Some("1 more line · click to show".to_owned()),
            Self::Lines(lines) => Some(format!("{lines} more lines · click to show")),
            Self::Text => Some("More text · click to show".to_owned()),
        }
    }
}

/// The first [`COLLAPSED_LINES`] lines of `text`, up to [`COLLAPSED_CHARS`], and what that leaves
/// out; or all of it when [`Fold::Expanded`].
pub fn collapse(text: &str, fold: Fold) -> (String, Hidden) {
    if fold == Fold::Expanded {
        return (text.to_owned(), Hidden::Nothing);
    }
    let lines: Vec<&str> = text.lines().collect();
    let shown = lines.len().min(COLLAPSED_LINES);
    let first = if shown < lines.len() {
        lines[..shown].join("\n")
    } else {
        text.to_owned()
    };
    let cut = cut_chars(&first);
    let hidden = match (lines.len() - shown, &cut) {
        (0, None) => Hidden::Nothing,
        (0, Some(_)) => Hidden::Text,
        (more, _) => Hidden::Lines(more),
    };
    (cut.unwrap_or(first), hidden)
}

/// `text` cut at [`COLLAPSED_CHARS`], when it is longer.
fn cut_chars(text: &str) -> Option<String> {
    let (end, _) = text.char_indices().nth(COLLAPSED_CHARS)?;
    Some(format!("{}…", &text[..end]))
}
