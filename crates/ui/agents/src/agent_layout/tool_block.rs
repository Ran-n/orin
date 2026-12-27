/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 16:03:24.799411
+ Revised: 	2026/12/27 04:03:56.680804
*/

//! What a tool call took and gave back, under its line: an IN row with the command or input and
//! an OUT row with what came back, each folded to its first four lines (a click shows the rest), as
//! the Claude Code extension for VS Code clips them; and each change as a diff (`diff_block.rs`).

use super::{diff_block::DiffAt, press::fold_line};
use crate::{
    agent_details::tool_text::{Fold, Hidden, collapse, relative_to, tool_input, tool_output},
    agent_view::AgentView,
    controls::{Availability, measured},
    texts::tools as texts,
    theme,
};
use gpui::{AnyElement, Context, Div, SharedString, div, prelude::*, rgb};
use orin_agents::ToolCall;

/// The room a label's column gives each letter of the longer label, and the space around it.
const LABEL_LETTER: f32 = 8.0;
const LABEL_PADDING: f32 = 16.0;

/// The status as a colour: done, failed, running, or (faint) waiting or left unfinished.
pub(super) fn status_color(status: &str) -> u32 {
    let colors = theme::colors();
    match status {
        "completed" => colors.git.added,
        "failed" => colors.error,
        "in_progress" => colors.warning,
        _ => colors.faint,
    }
}

/// One row: its label (IN, OUT) in a fixed column, then the text in the code font.
fn labelled(label: &'static str, text: String) -> Div {
    let colors = theme::colors();
    theme::row()
        .items_start()
        .border_t_1()
        .border_color(rgb(colors.border))
        .child(label_cell(label))
        .child(text_cell(text))
}

/// The labels' column, as wide for both rows so their texts line up.
fn label_width() -> f32 {
    let longest = [Label::In, Label::Out].map(|label| label.word().chars().count());
    longest[0].max(longest[1]) as f32 * LABEL_LETTER + LABEL_PADDING
}

fn label_cell(label: &'static str) -> Div {
    div()
        .flex_shrink_0()
        .w(theme::scaled(label_width()))
        .whitespace_nowrap()
        .px_2()
        .py_1()
        .text_size(theme::scaled(theme::TINY_TEXT))
        .text_color(rgb(theme::colors().muted))
        .child(label)
}

fn text_cell(text: String) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .px_2()
        .py_1()
        .whitespace_normal()
        .font_family(theme::code_font())
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(theme::colors().soft_text))
        .child(text)
}

impl AgentView {
    /// What `tool` took and gave back, under its line: its IN and OUT rows in a quiet box, and
    /// each change it made as a diff. A change says what it took better than its input does, so a
    /// call with diffs shows no IN.
    pub(super) fn call_details(&self, tool: &ToolCall, cx: &Context<Self>) -> AnyElement {
        let input = tool_input(tool, &self.root)
            .filter(|_| tool.diffs.is_empty())
            .map(|input| self.folded_row(CallRow::new(Label::In, &tool.id), &input, cx));
        let output = tool_output(tool).map(|output| {
            let row = CallRow::new(Label::Out, &tool.id);
            self.folded_row(row, &relative_to(&output, &self.root), cx)
        });
        let rows = (input.is_some() || output.is_some()).then(|| io_box(input, output));
        let diffs = tool.diffs.iter().enumerate().map(|(number, diff)| {
            self.diff_block(DiffAt::new(&tool.id, number, &tool.status), diff, cx)
        });
        theme::column()
            .children(rows)
            .children(diffs)
            .into_any_element()
    }

    /// Whether the fold `id` shows everything or its first lines only.
    pub(super) fn fold_of(&self, id: &str) -> Fold {
        if self.open.contains(id) {
            Fold::Expanded
        } else {
            Fold::Collapsed
        }
    }

    /// An IN or OUT row, folded to its first lines; a click shows or hides the rest.
    fn folded_row(&self, row: CallRow, text: &str, cx: &Context<Self>) -> AnyElement {
        let CallRow { label, call } = row;
        let id = format!("{}-{call}", label.key());
        let (shown, hidden) = collapse(text, self.fold_of(&id));
        let key = format!("tool-{id}");
        let row = theme::column()
            .id(SharedString::from(key.clone()))
            .relative()
            .child(measured(key, Availability::Enabled, &self.controls))
            .child(labelled(label.word(), shown))
            .children(hidden_note(hidden));
        fold_line(row, id, cx).into_any_element()
    }
}

/// One of a call's rows: which, and whose.
#[derive(Clone, Copy)]
struct CallRow<'a> {
    label: Label,
    call: &'a str,
}

impl<'a> CallRow<'a> {
    fn new(label: Label, call: &'a str) -> Self {
        Self { label, call }
    }
}

/// Which of a call's rows: what it took, or what it gave back.
#[derive(Clone, Copy)]
enum Label {
    In,
    Out,
}

impl Label {
    fn word(self) -> &'static str {
        match self {
            Self::In => texts::input(),
            Self::Out => texts::output(),
        }
    }

    /// The part of its fold's id and control key: `in-<call>`, `out-<call>`.
    fn key(self) -> &'static str {
        match self {
            Self::In => "in",
            Self::Out => "out",
        }
    }
}

/// The IN and OUT rows in their quiet box.
fn io_box(input: Option<AnyElement>, output: Option<AnyElement>) -> Div {
    let colors = theme::colors();
    theme::column()
        .mt_1()
        .rounded(theme::scaled(theme::RADIUS))
        .border_1()
        .border_color(rgb(colors.border))
        .bg(rgb(colors.panel))
        .children(input)
        .children(output)
}

/// "N more lines · click to show" under a collapsed output, when something is hidden.
fn hidden_note(hidden: Hidden) -> Option<Div> {
    let note = hidden.note()?;
    Some(
        div()
            .px_2()
            .pb_1()
            .text_size(theme::scaled(theme::TINY_TEXT))
            .text_color(rgb(theme::colors().muted))
            .child(note),
    )
}

#[cfg(test)]
mod tests {
    use super::status_color;
    use crate::theme;

    #[test]
    fn unit_a_call_status_has_its_colour_and_an_unknown_one_is_faint() {
        let colors = theme::colors();
        assert_eq!(status_color("completed"), colors.git.added);
        assert_eq!(status_color("failed"), colors.error);
        assert_eq!(status_color("in_progress"), colors.warning);
        assert_eq!(status_color("pending"), colors.faint);
        assert_eq!(status_color(""), colors.faint);
    }
}
