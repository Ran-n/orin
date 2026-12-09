/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 01:24:47.467173
+ Revised: 	2026/12/02 16:35:29.261622
*/

//! What the conversation learns when the developer accepts or undoes the agent's changes to a
//! file, or one of them: an accepted file stops counting as one to review, and an undo gets a
//! notice and a line of its own at the start of the draft, which the agent reads with the next
//! message, never silently.
//!
//! Doesn't own: staging or undoing on disk (the Changes tab and `undo.rs`, through the project
//! crate).

use super::{AgentView, requests::REVIEW};
use gpui::Context;
use orin_project::UndoneEdit;
use std::{ops::RangeInclusive, path::Path};

/// The notice the conversation shows after an undo, for `path` as the project names it.
pub fn undone_notice(path: &str) -> String {
    format!("You undid the agent's changes to {path}")
}

/// The line put at the start of the draft after an undo.
pub fn undone_line(path: &str) -> String {
    format!("I undid your changes to {path}.")
}

/// The notice after one change was undone.
pub fn change_undone_notice(path: &str, undone: &UndoneEdit) -> String {
    format!("You undid the agent's change to {}", where_in(path, undone))
}

/// The line put at the start of the draft after one change was undone.
pub fn change_undone_line(path: &str, undone: &UndoneEdit) -> String {
    format!("I undid your change to {}.", where_in(path, undone))
}

/// `path` and where in it: "src/app.rs (lines 12–18)", or that the file is gone.
fn where_in(path: &str, undone: &UndoneEdit) -> String {
    match &undone.lines {
        Some(lines) => format!("{path} ({})", lines_text(lines)),
        None => format!("{path}, which removed the file"),
    }
}

fn lines_text(lines: &RangeInclusive<usize>) -> String {
    if lines.start() == lines.end() {
        format!("line {}", lines.start())
    } else {
        format!("lines {}–{}", lines.start(), lines.end())
    }
}

impl AgentView {
    /// The developer accepted the agent's change to `reported` (the path as the agent reported it).
    pub fn accepted(&mut self, reported: &Path, cx: &mut Context<Self>) {
        self.ask(&REVIEW, |session| {
            session.mark_reviewed(reported);
            Ok(())
        });
        self.poll(cx);
        cx.notify();
    }

    /// The developer undid the agent's changes to `path` (as the project names it, with `/`).
    pub fn note_undone(&mut self, path: &str, cx: &mut Context<Self>) {
        self.tell_undone(undone_notice(path), &undone_line(path), cx);
    }

    /// The developer undid one of the agent's changes to `path`.
    pub(super) fn note_change_undone(
        &mut self,
        path: &str,
        undone: &UndoneEdit,
        cx: &mut Context<Self>,
    ) {
        let line = change_undone_line(path, undone);
        self.tell_undone(change_undone_notice(path, undone), &line, cx);
    }

    /// Show `notice` in the conversation and put `line` on a line of its own at the start of the
    /// draft, so what the developer types next starts below it.
    fn tell_undone(&mut self, notice: String, line: &str, cx: &mut Context<Self>) {
        self.ask(&REVIEW, |session| {
            session.note(&notice);
            Ok(())
        });
        let inserted = format!("{line}\n");
        self.composer.update(cx, |editor, cx| {
            editor.replace(0..0, &inserted, cx);
        });
        self.poll(cx);
        cx.notify();
    }
}
