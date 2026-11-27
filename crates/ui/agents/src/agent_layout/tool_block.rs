// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 16:03:24.799411
//+ Revised: 	2026/11/25 19:51:03.276593
// -----------------------------------------------------------------------------

//! What a tool call took and gave back, shown when its line is opened: an IN row with the
//! command or input, and an OUT row with the first six lines of what came back (click to see all
//! of it).

use super::press::fold_line;
use crate::{
    agent_details::tool_text::{Fold, Hidden, collapse, relative_to, tool_input, tool_output},
    agent_view::AgentView,
    controls::{Availability, measured},
    theme,
};
use gpui::{AnyElement, Context, Div, SharedString, div, prelude::*, rgb};
use orin_agents::ToolCall;

const LABEL_WIDTH: f32 = 40.0;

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

fn label_cell(label: &'static str) -> Div {
    div()
        .flex_shrink_0()
        .w(theme::scaled(LABEL_WIDTH))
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
    /// The IN and OUT rows of `tool`, in a quiet box under its line.
    pub(super) fn call_details(&self, tool: &ToolCall, cx: &Context<Self>) -> AnyElement {
        let colors = theme::colors();
        theme::column()
            .mt_1()
            .rounded(theme::scaled(theme::RADIUS))
            .border_1()
            .border_color(rgb(colors.border))
            .bg(rgb(colors.panel))
            .children(tool_input(tool, &self.root).map(|input| labelled("IN", input)))
            .children(
                tool_output(tool)
                    .map(|output| self.output_row(tool, &relative_to(&output, &self.root), cx)),
            )
            .into_any_element()
    }

    /// The OUT row, collapsed past six lines; a click shows or hides the rest.
    fn output_row(&self, tool: &ToolCall, output: &str, cx: &Context<Self>) -> AnyElement {
        let id = format!("out-{}", tool.id);
        let fold = if self.open.contains(&id) {
            Fold::Expanded
        } else {
            Fold::Collapsed
        };
        let (shown, hidden) = collapse(output, fold);
        let key = format!("tool-out-{}", tool.id);
        let output = theme::column()
            .id(SharedString::from(key.clone()))
            .relative()
            .child(measured(key, Availability::Enabled, &self.controls))
            .child(labelled("OUT", shown))
            .children(hidden_note(hidden));
        fold_line(output, id, cx).into_any_element()
    }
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
