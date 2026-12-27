/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 17:28:12.081938
+ Revised: 	2026/12/27 04:04:01.415216
*/

//! How a tile looks: a header with the status dot, task and state; the newest lines of activity;
//! and a footer with the model, changed files and turn time, or the question the agent is asking
//! with its choices, or the first line of its failure. Text that doesn't fit ends with "…".

use super::{AgentTile, OpenTile, Shown};
use crate::{
    agent_view::{status_color, status_label},
    controls::{Availability, RING, measured, pressable_once},
    theme,
};
use gpui::{AnyElement, Context, Div, SharedString, Stateful, Window, div, prelude::*, px, rgb};
use orin_agents::{ActivityLine, AgentGroup, AgentStatus, CallState};
use std::rc::Rc;

pub const TILE_HEIGHT: f32 = 200.0;
const STATUS_DOT: f32 = 8.0;
const DONE: &str = "✓";
const RUNNING: &str = "●";
/// The turn ended with no result for the call.
const STOPPED: &str = "–";
const PADDING: f32 = 8.0;
const BORDER: f32 = 1.0;

impl Render for AgentTile {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.follow_language(cx);
        let id = format!("agent-tile-{}", self.index);
        let tile = tile_box(&id, self.shown.status)
            .child(header(&self.shown))
            .child(activity(&self.shown))
            .child(self.footer(cx))
            .children(self.unread.then(corner_dot))
            .child(measured(id, Availability::Enabled, &self.controls));
        let open =
            Rc::new(|_: &mut Self, _: &mut Window, cx: &mut Context<Self>| cx.emit(OpenTile));
        ringed(pressable_once(tile, theme::colors().text, cx, open))
    }
}

/// The unread dot, in the tile's top right corner.
fn corner_dot() -> Div {
    div()
        .absolute()
        .top(px(3.))
        .right(px(3.))
        .child(crate::agent_list::unread::unread_dot())
}

/// The tile with the keyboard on it: its border thickens into the ring and its padding gives way.
fn ringed(tile: Stateful<Div>) -> Stateful<Div> {
    tile.focus(|style| {
        style
            .border_2()
            .border_color(rgb(theme::colors().text))
            .p(px(PADDING - (RING - BORDER)))
    })
}

/// The tile's box, outlined in the warning colour while its agent needs the user.
fn tile_box(id: &str, status: AgentStatus) -> Stateful<Div> {
    let colors = theme::colors();
    let needs_you = status.group() == AgentGroup::NeedsYou;
    theme::column()
        .id(SharedString::from(id.to_owned()))
        .relative()
        .h(theme::scaled(TILE_HEIGHT))
        .min_w_0()
        .p(px(PADDING))
        .gap_1()
        .rounded(theme::scaled(theme::RADIUS))
        .border_1()
        .border_color(rgb(if needs_you {
            colors.warning
        } else {
            colors.border
        }))
        .bg(rgb(colors.panel))
}

fn header(shown: &Shown) -> Div {
    let colors = theme::colors();
    theme::row()
        .gap_2()
        .child(status_dot(shown.status))
        .child(
            theme::ellipsized(shown.title.clone())
                .flex_grow()
                .text_color(rgb(colors.text)),
        )
        .child(state_pill(shown.status))
}

/// The status dot at the start of the header, in the status colour.
fn status_dot(status: AgentStatus) -> Div {
    div()
        .flex_shrink_0()
        .size(theme::scaled(STATUS_DOT))
        .rounded_full()
        .bg(rgb(status_color(status)))
}

/// The status in words, at the end of the header.
fn state_pill(status: AgentStatus) -> Div {
    let colors = theme::colors();
    div()
        .flex_shrink_0()
        .px_2()
        .rounded_full()
        .border_1()
        .border_color(rgb(colors.border))
        .text_size(theme::scaled(theme::TINY_TEXT))
        .text_color(rgb(colors.soft_text))
        .child(status_label(status))
}

/// The newest lines, oldest first: tool calls with ✓, ● or –, and the start of each reply.
fn activity(shown: &Shown) -> Div {
    let colors = theme::colors();
    theme::column()
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .gap_0p5()
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(colors.text))
        .children(shown.lines.iter().map(activity_line))
}

/// One activity line: a tool call with its state mark, or a reply's first line.
fn activity_line(line: &ActivityLine) -> AnyElement {
    match line {
        ActivityLine::Tool { title, state } => {
            let (mark, color) = call_mark(*state);
            tool_line(title, mark, color).into_any_element()
        }
        ActivityLine::Reply(text) => {
            text_line(text, theme::SMALL_TEXT, theme::colors().soft_text).into_any_element()
        }
    }
}

/// The mark for how far a call got, and its colour.
fn call_mark(state: CallState) -> (&'static str, u32) {
    let colors = theme::colors();
    match state {
        CallState::Done => (DONE, colors.accent),
        CallState::Running => (RUNNING, colors.warning),
        CallState::Stopped => (STOPPED, colors.faint),
    }
}

/// A tool call's line: its state `mark` in `color`, then its title.
fn tool_line(title: &str, mark: &'static str, color: u32) -> Div {
    theme::row()
        .gap_1()
        .child(div().flex_shrink_0().text_color(rgb(color)).child(mark))
        .child(theme::clipped(title.to_owned()).flex_1())
}

/// One clipped line of text. A row, so it keeps its own height in the tile's columns, where
/// clipped text alone would grow or collapse.
pub(super) fn text_line(text: &str, size: f32, color: u32) -> Div {
    theme::row()
        .text_size(theme::scaled(size))
        .text_color(rgb(color))
        .child(theme::ellipsized(text.to_owned()).flex_grow())
}
