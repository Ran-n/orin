/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 03:04:33.804108
+ Revised: 	2026/12/02 16:35:27.039963
*/

//! A call's change as a small inline diff under its line: the file's path (a click opens it),
//! then removed lines on the removed ground and added lines on the added ground, cut after
//! `DIFF_LINES` lines until clicked.

use super::press::fold_line;
use crate::{
    agent_details::tool_text::Fold,
    agent_view::{AgentAction, AgentView, undo::ChangeKey},
    controls::{Availability, ControlSpec, measured},
    theme,
};
use gpui::{AnyElement, Context, Div, SharedString, div, prelude::*, rgb};
use orin_agents::{
    ToolDiff,
    line_diff::{LineChange, line_diff},
};
use std::path::PathBuf;

/// The lines a folded diff shows.
pub const DIFF_LINES: usize = 12;

/// Which diff of which call: diff `number` of call `call`, whose status is `status`.
#[derive(Clone, Copy)]
pub struct DiffAt<'a> {
    call: &'a str,
    number: usize,
    status: &'a str,
}

impl<'a> DiffAt<'a> {
    pub fn new(call: &'a str, number: usize, status: &'a str) -> Self {
        Self {
            call,
            number,
            status,
        }
    }

    pub fn key(&self) -> ChangeKey {
        ChangeKey::new(self.call, self.number)
    }

    /// The call finished, so its change is written: one waiting on permission or still running
    /// isn't, and one that failed never was.
    pub fn finished(&self) -> bool {
        self.status == "completed"
    }
}

/// The lines of `diff` to draw, and how many a fold leaves out.
pub fn shown_lines(diff: &ToolDiff, fold: Fold) -> (Vec<(LineChange, &str)>, usize) {
    let mut lines = line_diff(&diff.old_text, &diff.new_text);
    let hidden = match fold {
        Fold::Expanded => 0,
        Fold::Collapsed => lines.len().saturating_sub(DIFF_LINES),
    };
    lines.truncate(lines.len() - hidden);
    (lines, hidden)
}

impl AgentView {
    /// The diff `at`, in a quiet box.
    pub(super) fn diff_block(&self, at: DiffAt, diff: &ToolDiff, cx: &Context<Self>) -> AnyElement {
        let id = format!("diff-{}-{}", at.call, at.number);
        let (lines, hidden) = shown_lines(diff, self.fold_of(&id));
        let colors = theme::colors();
        let body = theme::column()
            .id(SharedString::from(id.clone()))
            .relative()
            .child(measured(id.clone(), Availability::Enabled, &self.controls))
            .font_family(theme::code_font())
            .text_size(theme::scaled(theme::TINY_TEXT))
            .children(
                lines
                    .into_iter()
                    .map(|(change, text)| diff_line(change, text)),
            )
            .children(more_note(hidden));
        let body = if self.is_rejected(at) {
            super::diff_decision::struck(body)
        } else {
            body
        };
        theme::column()
            .mt_1()
            .rounded(theme::scaled(theme::RADIUS))
            .border_1()
            .border_color(rgb(colors.border))
            .bg(rgb(colors.panel))
            .overflow_hidden()
            .child(self.diff_path(at, &diff.path, cx))
            .child(fold_line(body, id, cx))
            .children(self.diff_decision(at, cx))
            .into_any_element()
    }

    /// The changed file's path, which opens it in the documents.
    fn diff_path(&self, at: DiffAt, path: &str, cx: &Context<Self>) -> AnyElement {
        let shown = crate::agent_details::shown_path(std::path::Path::new(path), &self.root);
        let target = PathBuf::from(path);
        ControlSpec::new(
            format!("diff-open-{}-{}", at.call, at.number),
            &self.controls,
            cx,
        )
        .full_width()
        .tooltip("Open the file")
        .text(shown, move |_, _, cx| {
            cx.emit(AgentAction::OpenFile(target.clone()))
        })
    }
}

/// One line with its sign, on the ground of its change.
fn diff_line(change: LineChange, text: &str) -> Div {
    let colors = theme::colors();
    let (sign, ground, ink) = match change {
        LineChange::Kept => (" ", None, colors.soft_text),
        LineChange::Removed => ("-", Some(colors.removed_surface), colors.git.deleted),
        LineChange::Added => ("+", Some(colors.added_surface), colors.git.added),
    };
    let line = theme::row()
        .px_2()
        .gap_2()
        .whitespace_nowrap()
        .overflow_hidden()
        .child(div().flex_shrink_0().text_color(rgb(ink)).child(sign))
        .child(
            div()
                .text_color(rgb(colors.soft_text))
                .child(text.to_owned()),
        );
    match ground {
        Some(ground) => line.bg(rgb(ground)),
        None => line,
    }
}

/// "N more lines · click to show" under a folded diff.
fn more_note(hidden: usize) -> Option<Div> {
    let note = match hidden {
        0 => return None,
        1 => "1 more line · click to show".to_owned(),
        lines => format!("{lines} more lines · click to show"),
    };
    Some(
        div()
            .px_2()
            .py_1()
            .text_color(rgb(theme::colors().muted))
            .child(note),
    )
}
