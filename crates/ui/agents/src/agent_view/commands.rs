// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 05:41:50.254852
//+ Revised: 	2026/11/30 05:41:50.254852
// -----------------------------------------------------------------------------

//! The agent's slash commands in the message box, without drawing: when the draft is a command
//! being typed, which commands match it, and what the menu remembers between frames.
//!
//! Doesn't own: the keys and picking (`command_menu.rs`) or how the menu is drawn
//! (`agent_layout/command_menu.rs`).

use orin_agents::AvailableCommand;

/// Which way Up or Down moves the highlight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    Up,
    Down,
}

/// The name typed after a leading `/`, while the draft is nothing else: letters, digits, `-`,
/// `_` and `:`, with no space yet. Anything else is no command.
pub fn typed_command(draft: &str) -> Option<&str> {
    let typed = draft.strip_prefix('/')?;
    let is_name = typed
        .chars()
        .all(|character| character.is_alphanumeric() || matches!(character, '-' | '_' | ':'));
    is_name.then_some(typed)
}

/// The commands that match `typed`, as indices into `commands`: the names starting with it in
/// the agent's order, then the names containing it; case is ignored.
pub fn matching(commands: &[AvailableCommand], typed: &str) -> Vec<usize> {
    let typed = typed.to_lowercase();
    let names: Vec<String> = commands
        .iter()
        .map(|command| command.name.to_lowercase())
        .collect();
    let starting = (0..names.len()).filter(|&index| names[index].starts_with(&typed));
    let containing = (0..names.len())
        .filter(|&index| !names[index].starts_with(&typed) && names[index].contains(&typed));
    starting.chain(containing).collect()
}

/// What the command menu keeps between frames. Whether it is open follows from the draft.
#[derive(Debug, Default)]
pub struct CommandMenu {
    /// The highlighted command's name, so a new list keeps it; the first row when it's gone.
    highlighted: Option<String>,
    /// The draft Escape closed the menu on: it stays closed until the draft changes.
    dismissed_for: Option<String>,
    /// The draft the `/` button opened the whole list on, when it was no command being typed.
    listed_for: Option<String>,
    /// The draft a picked command's input hint is shown after, until the user types.
    hinted_for: Option<String>,
}

impl CommandMenu {
    /// What the open menu filters by for `draft`; `None` while it is closed.
    pub fn filter<'a>(&self, draft: &'a str) -> Option<&'a str> {
        if self.listed_for.as_deref() == Some(draft) {
            return Some("");
        }
        let typed = typed_command(draft)?;
        (self.dismissed_for.as_deref() != Some(draft)).then_some(typed)
    }

    /// The rows the menu shows for `draft`, as indices into `commands`; `None` while it is closed,
    /// which it always is while the agent offers no commands.
    pub fn rows(&self, commands: &[AvailableCommand], draft: &str) -> Option<Vec<usize>> {
        if commands.is_empty() {
            return None;
        }
        self.filter(draft).map(|typed| matching(commands, typed))
    }

    /// Which of `rows` is highlighted.
    pub fn highlighted_row(&self, commands: &[AvailableCommand], rows: &[usize]) -> usize {
        let Some(name) = self.highlighted.as_deref() else {
            return 0;
        };
        rows.iter()
            .position(|&index| commands[index].name == name)
            .unwrap_or(0)
    }

    /// Move the highlight one row, wrapping at either end; the row it lands on.
    pub fn step(&mut self, commands: &[AvailableCommand], rows: &[usize], way: Move) -> usize {
        if rows.is_empty() {
            return 0;
        }
        let current = self.highlighted_row(commands, rows);
        let next = match way {
            Move::Down => (current + 1) % rows.len(),
            Move::Up => (current + rows.len() - 1) % rows.len(),
        };
        self.highlighted = Some(commands[rows[next]].name.clone());
        next
    }

    /// Escape: closed on `draft`, which stays as it is.
    pub fn dismiss(&mut self, draft: &str) {
        self.listed_for = None;
        self.dismissed_for = Some(draft.to_owned());
    }

    /// The `/` button on a draft that is no command being typed: the whole list.
    pub fn list_all(&mut self, draft: &str) {
        self.dismissed_for = None;
        self.listed_for = Some(draft.to_owned());
    }

    /// A command was picked and `draft` is the text it left; `hinted` when its input hint shows.
    pub fn picked(&mut self, draft: &str, hint: Option<&str>) {
        *self = Self {
            hinted_for: hint.map(|_| draft.to_owned()),
            ..Self::default()
        };
    }

    /// The draft is now `draft`: what Escape and the button chose for another text is forgotten.
    /// `true` when a shown hint must go, because the user typed.
    pub fn draft_changed(&mut self, draft: &str) -> bool {
        let differs = |kept: &Option<String>| kept.as_deref().is_some_and(|kept| kept != draft);
        if differs(&self.dismissed_for) {
            self.dismissed_for = None;
        }
        if differs(&self.listed_for) {
            self.listed_for = None;
        }
        let hint_gone = differs(&self.hinted_for);
        if hint_gone {
            self.hinted_for = None;
        }
        hint_gone
    }
}

#[cfg(test)]
mod tests;
