// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 05:41:50.845860
//+ Revised: 	2026/11/30 05:41:50.845860
// -----------------------------------------------------------------------------

//! The slash-command menu, directly above the message box and as wide as it: one row per
//! matching command, `/name` in bold and its description cut to one line, and the `/` button
//! in the box's footer that opens it.

use crate::{
    agent_view::AgentView,
    assets::Icon,
    controls::{ControlSpec, Emphasis},
    theme,
};
use gpui::{AnyElement, Context, Div, FontWeight, div, prelude::*, rgb};
use orin_agents::AvailableCommand;

/// The rows shown before the menu scrolls.
pub const MENU_ROWS: f32 = 8.0;

impl AgentView {
    /// The open menu's rows, or the one row saying nothing matches; `None` while it is closed.
    pub(super) fn command_menu_list(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let rows = self.command_rows(cx)?;
        let highlighted = self.highlighted_command(&rows);
        let shown: Vec<AnyElement> = rows
            .iter()
            .enumerate()
            .map(|(row, &index)| {
                let emphasis = if row == highlighted {
                    Emphasis::Selected
                } else {
                    Emphasis::Normal
                };
                self.command_row(index, emphasis, cx)
            })
            .collect();
        let empty = shown
            .is_empty()
            .then(|| no_match(self.command_filter(cx).unwrap_or_default()));
        Some(
            menu_frame("command-menu")
                .track_scroll(&self.command_scroll)
                .children(empty)
                .children(shown)
                .into_any_element(),
        )
    }

    /// One command: a click or Enter on it (once reached with Tab) picks it. The highlighted row
    /// is drawn with `Emphasis::Selected`.
    fn command_row(&self, index: usize, emphasis: Emphasis, cx: &Context<Self>) -> AnyElement {
        let command = &self.snapshot.commands[index];
        ControlSpec::new(format!("agent-command-{index}"), &self.controls, cx)
            .full_width()
            .emphasis(emphasis)
            .element(row_content(command), move |view, window, cx| {
                view.pick_command(index, window, cx)
            })
    }

    /// The `/` button, while the agent offers commands.
    pub(super) fn commands_button(&self, cx: &Context<Self>) -> Option<AnyElement> {
        if self.snapshot.commands.is_empty() {
            return None;
        }
        let button = ControlSpec::new("agent-commands", &self.controls, cx)
            .tooltip("Commands (/)")
            .icon(Icon::SquareSlash, |view, window, cx| {
                view.open_commands(window, cx)
            });
        Some(button)
    }
}

/// A menu's box above the message box: the theme's raised ground and border line, scrolling past
/// `MENU_ROWS` rows. The mention menu uses it too.
pub(super) fn menu_frame(id: &'static str) -> gpui::Stateful<Div> {
    let colors = theme::colors();
    theme::column()
        .id(id)
        .flex_shrink_0()
        .max_h(theme::scaled(MENU_ROWS * theme::CONTROL_HEIGHT + 2.0))
        .overflow_y_scroll()
        .mx_3()
        .mb_1()
        .rounded(theme::scaled(theme::RADIUS))
        .border_1()
        .border_color(rgb(colors.border))
        .bg(rgb(colors.raised))
}

/// `/name` in the text colour and bold, then the description in `muted`, cut with "…".
fn row_content(command: &AvailableCommand) -> AnyElement {
    let colors = theme::colors();
    let name = div()
        .flex_shrink_0()
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(colors.text))
        .child(format!("/{}", command.name));
    let description = div()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .text_color(rgb(colors.muted))
        .child(command.description.clone());
    theme::row()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .gap_2()
        .px_2()
        .child(name)
        .child(description)
        .into_any_element()
}

fn no_match(typed: &str) -> Div {
    note_row(
        format!("No command matches /{typed}"),
        theme::colors().muted,
    )
}

/// A row of a menu that says something instead of offering a choice.
pub(super) fn note_row(text: String, color: u32) -> Div {
    div()
        .px_2()
        .py_1()
        .min_h(theme::scaled(theme::CONTROL_HEIGHT))
        .flex()
        .items_center()
        .whitespace_normal()
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(color))
        .child(text)
}
