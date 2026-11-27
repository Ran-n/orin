// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 14:19:29.570574
//+ Revised: 	2026/11/26 15:30:44.636305
// -----------------------------------------------------------------------------

//! One session's row: its status dot (pulsing while it works), its task and agent, one line on
//! what it is doing or needs, and × to close it.

use super::Selection;
use crate::{
    agent_list::{AgentList, AgentTab, pulse, short_label},
    agent_view::{status_color, status_label},
    assets::Icon,
    controls::{ControlSpec, RING, measured, pressable},
    motion::reduce_motion,
    shared::SharedAccess,
    theme,
};
use gpui::{AnyElement, Context, Div, SharedString, Stateful, Window, div, prelude::*, px, rgb};
use orin_agents::{AgentGroup, AgentSnapshot, AgentStatus, Provider};
use std::rc::Rc;

const STATUS_DOT_SIZE: f32 = 7.0;
const ROW_PADDING: f32 = 5.0;
const ROW_LEFT: f32 = 12.0;
const ROW_RIGHT: f32 = 4.0;

/// The row being drawn: its session's place, whether it is selected, and its control id.
struct Row {
    index: usize,
    selection: Selection,
    id: String,
}

/// The dot in the status colour; a working session's dot pulses unless motion is reduced.
fn status_dot(status: AgentStatus) -> AnyElement {
    let dot = div()
        .size(theme::scaled(STATUS_DOT_SIZE))
        .flex_shrink_0()
        .rounded_full()
        .bg(rgb(status_color(status)));
    if status.group() != AgentGroup::Working || reduce_motion() {
        return dot.into_any_element();
    }
    // Stepped, redrawn by the list's pulse timer: an animation would redraw every frame.
    dot.opacity(pulse::opacity_now()).into_any_element()
}

/// A row's box, in the colours of the selected row or of the others.
fn row_box(id: &str, selection: Selection) -> Stateful<Div> {
    let colors = theme::colors();
    theme::row()
        .id(SharedString::from(id.to_owned()))
        .group(SharedString::from(id.to_owned()))
        .relative()
        .flex_shrink_0()
        .py(theme::scaled(ROW_PADDING))
        .pl(px(ROW_LEFT))
        .pr(px(ROW_RIGHT))
        .gap_2()
        .when(selection == Selection::Selected, |row| {
            row.bg(rgb(colors.active))
        })
        .hover(|style| style.bg(rgb(colors.hover)))
}

/// The row with the keyboard on it: the ring takes its room from the padding, so no row moves.
fn ringed(row: Stateful<Div>) -> Stateful<Div> {
    row.focus(|style| {
        style
            .border_2()
            .border_color(rgb(theme::colors().text))
            .py(theme::scaled(ROW_PADDING) - px(RING))
            .pl(px(ROW_LEFT - RING))
            .pr(px(ROW_RIGHT - RING))
    })
}

/// The task (or "Claude 1" before there is one) with the agent's short name at the right.
fn title_line(
    tab: &AgentTab,
    snapshot: &AgentSnapshot,
    number: usize,
    selection: Selection,
) -> Div {
    let title = snapshot
        .task_title()
        .unwrap_or_else(|| format!("{} {number}", short_label(tab.provider)));
    theme::row()
        .gap_2()
        .min_w_0()
        .child(title_text(title, selection))
        .child(agent_label(tab.provider))
}

/// The title, in the bright text colour while the row is selected.
fn title_text(title: String, selection: Selection) -> Div {
    let colors = theme::colors();
    let color = if selection == Selection::Selected {
        colors.text
    } else {
        colors.soft_text
    };
    theme::clipped(title).flex_1().text_color(rgb(color))
}

fn agent_label(provider: Provider) -> Div {
    div()
        .flex_shrink_0()
        .text_size(theme::scaled(theme::TINY_TEXT))
        .text_color(rgb(theme::colors().muted))
        .child(short_label(provider))
}

/// The title above the summary line, in the space beside the status dot.
fn session_text(
    tab: &AgentTab,
    snapshot: &AgentSnapshot,
    number: usize,
    selection: Selection,
) -> Div {
    theme::column()
        .flex_1()
        .min_w_0()
        .child(title_line(tab, snapshot, number, selection))
        .child(summary_line(snapshot))
}

/// What the session is doing or needs, in the warning colour while it asks for permission.
fn summary_line(snapshot: &AgentSnapshot) -> Div {
    let colors = theme::colors();
    let color = if snapshot.status == AgentStatus::WaitingPermission {
        colors.warning
    } else {
        colors.muted
    };
    theme::clipped(snapshot.summary())
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(color))
}

impl AgentList {
    pub(super) fn session_row(
        &self,
        index: usize,
        selection: Selection,
        cx: &Context<Self>,
    ) -> AnyElement {
        let tab = &self.agents[index];
        let snapshot = &tab.view.read(cx).snapshot;
        let row = Row {
            index,
            selection,
            id: format!("agent-session-{index}"),
        };
        let content = row_box(&row.id, selection)
            .child(status_dot(snapshot.status))
            .child(session_text(tab, snapshot, index + 1, selection))
            .child(self.close_button(&row, snapshot.status, cx))
            .child(measured(row.id, !self.closing(cx), &self.controls));
        let select = Rc::new(
            move |list: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
                list.select_and_focus(index, window, cx);
            },
        );
        ringed(pressable(content, theme::colors().text, cx, select)).into_any_element()
    }

    /// Pressing a row selects its session and moves the keyboard focus into it.
    fn select_and_focus(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.select(index, cx);
        self.focus_selected(window, cx);
    }

    /// × shows on the selected row, and on the others while the pointer is over them or the
    /// keyboard is on it. On the others it is transparent, not hidden, so it stays in the Tab order.
    /// It is off while the session's box holds an unsent message, as a tab with unsaved edits is.
    fn close_button(&self, row: &Row, status: AgentStatus, cx: &Context<Self>) -> AnyElement {
        let draft = self
            .agents
            .get(row.index)
            .is_some_and(|tab| tab.view.read(cx).has_draft(cx));
        let tooltip = if draft {
            "Send or clear the unsent message to close this session".to_owned()
        } else {
            format!("Close session ({})", status_label(status))
        };
        let control = ControlSpec::new(format!("close-agent-{}", row.index), &self.controls, cx)
            .enabled(!self.closing(cx) && !draft)
            .single_press()
            .tooltip(tooltip);
        let control = match row.selection {
            Selection::Unselected => control.revealed_in(SharedString::from(row.id.clone())),
            _ => control,
        };
        let index = row.index;
        control.icon(Icon::Close, move |list, _, cx| list.close(index, cx))
    }
}
