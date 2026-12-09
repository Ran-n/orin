/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 01:24:46.681515
+ Revised: 	2026/12/02 16:35:25.764633
*/

//! Undoing an agent's edits to one file, leaving everything else in it as it is.
//!
//! Each edit is the text a change replaced and the text it put in its place. Undoing finds each
//! edit's new text, newest edit first, exactly once in what the file says by then, and puts the old
//! text back. Every edit is checked before anything is written: one that can't be found, is found
//! twice, or was shortened before Orin kept it refuses the whole undo, so the file is never left
//! half undone. A file Git tracks is never removed as one the agent created.
//!
//! Doesn't own: reading and writing the file (`saving.rs`), or which edits an agent made (the agents
//! crate, whose diffs the caller turns into [`Edit`]s).

#[cfg(test)]
mod tests;

use crate::{FileContent, Project, ProjectError};
use std::{
    ops::{Range, RangeInclusive},
    path::Path,
};

/// One of an agent's edits to a file: the text it replaced and the text it wrote.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Edit {
    /// What was there before; empty when the edit created the file.
    pub old_text: String,
    pub new_text: String,
    /// Orin kept only the start of a text that was too long, so the edit can't be reversed.
    pub shortened: bool,
}

/// What the file becomes once the edits are undone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reversed {
    Text(String),
    /// The agent created the file: undoing removes it.
    Deleted,
}

/// One edit undone: what the file became, and the lines of the old text in it (1-based, both
/// ends counted), where a removed file has none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UndoneEdit {
    pub reversed: Reversed,
    pub lines: Option<RangeInclusive<usize>>,
}

/// Why an undo was refused, or failed.
#[derive(Debug, thiserror::Error)]
pub enum RevertError {
    #[error("The agent made no edit to this file")]
    NoEdits,
    #[error("An edit's text isn't in the file any more")]
    NotFound,
    #[error("An edit's text is in the file more than once")]
    FoundTwice,
    #[error("An edit was too long for Orin to keep whole")]
    Shortened,
    /// The edit reads as creating the file, but Git tracks it, so it was there before: an agent's
    /// adapter may report a rewrite of a file as its creation until the write is done.
    #[error("Git tracks this file, so Orin won't remove it as one the agent created")]
    Tracked,
    #[error(transparent)]
    Project(#[from] ProjectError),
}

impl RevertError {
    /// Whether the file changed in a way the undo can't follow, rather than failing to be read or
    /// written.
    pub fn is_refusal(&self) -> bool {
        !matches!(self, Self::Project(_))
    }
}

/// `text` with `edits` (oldest first) undone, newest first.
pub fn reversed(text: &str, edits: &[Edit]) -> Result<Reversed, RevertError> {
    let (oldest, _) = edits.split_first().ok_or(RevertError::NoEdits)?;
    if edits.iter().any(|edit| edit.shortened) {
        return Err(RevertError::Shortened);
    }
    let mut current = text.to_owned();
    for (index, edit) in edits.iter().enumerate().rev() {
        let created = index == 0 && oldest.old_text.is_empty() && oldest.new_text == current;
        if created {
            return Ok(Reversed::Deleted);
        }
        current = undo(&current, edit)?.0;
    }
    Ok(Reversed::Text(current))
}

/// `text` with one edit undone: its new text, found once, back to its old text, and where the old
/// text now is. A file with Windows line ends is also searched for the edit written with them, as
/// an agent may report its edit with plain line feeds.
fn undo(text: &str, edit: &Edit) -> Result<(String, Range<usize>), RevertError> {
    match replace_once(text, &edit.new_text, &edit.old_text) {
        Err(RevertError::NotFound) if text.contains("\r\n") && !edit.new_text.contains('\r') => {
            let windows = |part: &str| part.replace('\n', "\r\n");
            replace_once(text, &windows(&edit.new_text), &windows(&edit.old_text))
        }
        result => result,
    }
}

fn replace_once(text: &str, find: &str, with: &str) -> Result<(String, Range<usize>), RevertError> {
    if find.is_empty() {
        // Empty text is found everywhere, so where it was can't be told.
        return Err(RevertError::FoundTwice);
    }
    let start = text.find(find).ok_or(RevertError::NotFound)?;
    // Overlapping matches count too: "aa" is in "aaa" twice.
    let step = text[start..].chars().next().map_or(1, char::len_utf8);
    if text[start + step..].contains(find) {
        return Err(RevertError::FoundTwice);
    }
    let end = start + find.len();
    let replaced = format!("{}{with}{}", &text[..start], &text[end..]);
    Ok((replaced, start..start + with.len()))
}

impl Project {
    /// Undo `edits` (oldest first) to the file at `relative`: write what it becomes, or remove it
    /// when the agent created it. Nothing is written when an edit can't be undone, or when the file
    /// changed on disk while this ran.
    pub fn revert_edits(&self, relative: &Path, edits: &[Edit]) -> Result<Reversed, RevertError> {
        let original = self.read_file(relative)?;
        let reversed = reversed(&original.text, edits).inspect_err(refused)?;
        self.write_reversed(&original, &reversed)?;
        tracing::info!(target: "orin::project", edits = edits.len(), "an agent's edits were undone");
        Ok(reversed)
    }

    /// Undo one edit to the file at `relative`, leaving the agent's other edits in place, and say
    /// where its old text now is. Refused and written as [`Self::revert_edits`] is.
    pub fn revert_edit(&self, relative: &Path, edit: &Edit) -> Result<UndoneEdit, RevertError> {
        let original = self.read_file(relative)?;
        let undone = undone_edit(&original.text, edit).inspect_err(refused)?;
        self.write_reversed(&original, &undone.reversed)?;
        tracing::info!(target: "orin::project", "one of an agent's edits was undone");
        Ok(undone)
    }

    /// Write what the file becomes, or remove it: never a file Git tracks.
    fn write_reversed(
        &self,
        original: &FileContent,
        reversed: &Reversed,
    ) -> Result<(), RevertError> {
        match reversed {
            Reversed::Text(text) => self.save_file(original, text).map(drop)?,
            Reversed::Deleted if self.git_tracks(&original.relative_path)? => {
                tracing::warn!(target: "orin::project", "an undo would remove a file Git tracks");
                return Err(RevertError::Tracked);
            }
            Reversed::Deleted => self.remove_file(original)?,
        }
        Ok(())
    }
}

/// `text` with one edit undone, and the lines its old text now takes.
pub fn undone_edit(text: &str, edit: &Edit) -> Result<UndoneEdit, RevertError> {
    let reversed = reversed(text, std::slice::from_ref(edit))?;
    let Reversed::Text(_) = &reversed else {
        return Ok(UndoneEdit {
            reversed,
            lines: None,
        });
    };
    // `reversed` found the edit, so it is found again, at the same place.
    let (after, put_back) = undo(text, edit)?;
    let first = after[..put_back.start].matches('\n').count() + 1;
    let last = first + after[put_back].trim_end_matches('\n').matches('\n').count();
    Ok(UndoneEdit {
        reversed,
        lines: Some(first..=last),
    })
}

fn refused(error: &RevertError) {
    tracing::warn!(target: "orin::project", %error, "an agent's edits could not be undone");
}
