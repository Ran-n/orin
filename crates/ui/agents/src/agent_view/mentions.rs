// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 05:41:50.542980
//+ Revised: 	2026/11/30 05:41:50.542980
// -----------------------------------------------------------------------------

//! `@` mentions in the message box, without drawing: the mention the caret is in, the text a
//! picked path puts in its place, and what the menu remembers between frames.
//!
//! Doesn't own: reading the project's files and the keys (`mention_menu.rs`), what is sent
//! (`orin_agents::mentions`) or how the menu is drawn (`agent_layout/mention_menu.rs`).

use super::commands::Move;
use std::ops::Range;

/// The mention being typed: where it is in the draft (from its `@` to the end of its word) and
/// the text typed after the `@`, up to the caret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypedMention<'a> {
    pub range: Range<usize>,
    pub typed: &'a str,
}

/// The mention the caret at `caret` is in: a word that starts with `@`, at the start of the draft
/// or after a space or line break. A quoted path is no longer being typed.
pub fn typed_mention(draft: &str, caret: usize) -> Option<TypedMention<'_>> {
    let before = draft.get(..caret)?;
    let start = before
        .char_indices()
        .rfind(|(_, character)| character.is_whitespace())
        .map_or(0, |(at, character)| at + character.len_utf8());
    let typed = before[start..].strip_prefix('@')?;
    if typed.contains('"') {
        return None;
    }
    let end = draft[caret..]
        .find(char::is_whitespace)
        .map_or(draft.len(), |offset| caret + offset);
    Some(TypedMention {
        range: start..end,
        typed,
    })
}

/// What a picked path puts in the draft: `@path ` with a space after it, quoted when the path
/// holds a space.
pub fn mention_text(path: &str) -> String {
    if path.contains(char::is_whitespace) {
        format!("@\"{path}\" ")
    } else {
        format!("@{path} ")
    }
}

/// What the mention menu keeps between frames. Whether it is open follows from the draft and its
/// caret.
#[derive(Debug, Default)]
pub struct MentionMenu {
    /// The highlighted path, so a new list keeps it; the first row when it's gone.
    highlighted: Option<String>,
    /// The draft Escape closed the menu on: it stays closed until the draft changes.
    dismissed_for: Option<String>,
}

impl MentionMenu {
    /// Whether Escape closed the menu on `draft`.
    pub fn dismissed(&self, draft: &str) -> bool {
        self.dismissed_for.as_deref() == Some(draft)
    }

    pub fn dismiss(&mut self, draft: &str) {
        self.dismissed_for = Some(draft.to_owned());
    }

    /// The draft is now `draft`: Escape's choice for another text is forgotten.
    pub fn draft_changed(&mut self, draft: &str) {
        if self
            .dismissed_for
            .as_deref()
            .is_some_and(|kept| kept != draft)
        {
            self.dismissed_for = None;
        }
    }

    /// Which of `rows` (the listed paths, best first) is highlighted.
    pub fn highlighted_row(&self, rows: &[&str]) -> usize {
        let Some(path) = self.highlighted.as_deref() else {
            return 0;
        };
        rows.iter().position(|row| *row == path).unwrap_or(0)
    }

    /// Move the highlight one row, wrapping at either end; the row it lands on.
    pub fn step(&mut self, rows: &[&str], way: Move) -> usize {
        if rows.is_empty() {
            return 0;
        }
        let current = self.highlighted_row(rows);
        let next = match way {
            Move::Down => (current + 1) % rows.len(),
            Move::Up => (current + rows.len() - 1) % rows.len(),
        };
        self.highlighted = Some(rows[next].to_owned());
        next
    }

    /// A path was picked: the menu starts afresh.
    pub fn picked(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests;
