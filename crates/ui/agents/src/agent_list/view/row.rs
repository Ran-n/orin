/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 14:19:29.570574
+ Revised: 	2026/12/23 17:25:53.498109
*/

//! One session's row: its status dot (pulsing while it works), its task and agent, one line on
//! what it is doing or needs, and × to close it.

use super::Selection;
use crate::{
    agent_list::{AgentList, AgentListEvent, pulse, rename::rename_element},
    agent_view::{status_color, status_label},
    assets::Icon,
    controls::{ControlSpec, RING, measured, pressable},
    motion::reduce_motion,
    shared::SharedAccess,
    shell_data::{Menu, RenameSpot},
    theme,
};
use gpui::{
    AnyElement, App, Context, Div, MouseButton, MouseDownEvent, SharedString, Stateful, Window,
    div, prelude::*, px, rgb,
};
use orin_agents::{AgentGroup, AgentSnapshot, AgentStatus};
use std::rc::Rc;

const STATUS_DOT_SIZE: f32 = 7.0;
const ROW_PADDING: f32 = 5.0;
const ROW_LEFT: f32 = 12.0;
const ROW_RIGHT: f32 = 4.0;

mod title;
#[cfg(all(test, feature = "test-support"))]
use title::LABEL_MIN;
use title::title_line;

/// The row being drawn: its session's place, whether it is selected, its control id, and the
/// name it goes by before it has a task.
struct Row {
    index: usize,
    selection: Selection,
    id: String,
    name: String,
    /// The session has news the user hasn't seen: a bold title and a dot.
    unread: bool,
}

/// Whether a state's dot pulses: while its agent works.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Pulse {
    Pulsing,
    Still,
}

/// A condition such as "this session works" reads as whether its dot pulses.
impl From<bool> for Pulse {
    fn from(works: bool) -> Self {
        if works { Self::Pulsing } else { Self::Still }
    }
}

/// The dot in the status colour; a working session's dot pulses unless motion is reduced.
fn status_dot(status: AgentStatus) -> AnyElement {
    let works = status.group() == AgentGroup::Working;
    state_dot(status_color(status), works.into())
}

/// A dot in `color`, pulsing unless motion is reduced.
pub(super) fn state_dot(color: u32, pulse: Pulse) -> AnyElement {
    let dot = div()
        .size(theme::scaled(STATUS_DOT_SIZE))
        .flex_shrink_0()
        .rounded_full()
        .bg(rgb(color));
    if pulse == Pulse::Still || reduce_motion() {
        return dot.into_any_element();
    }
    // Stepped, redrawn by the list's pulse timer: an animation would redraw every frame.
    dot.opacity(pulse::opacity_now()).into_any_element()
}

/// The right press that opens the session's menu, hanging from its row.
fn row_menu(
    index: usize,
    anchor: String,
    cx: &Context<AgentList>,
) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
    cx.listener(move |_, _: &MouseDownEvent, window, cx| {
        cx.stop_propagation();
        cx.emit(AgentListEvent::ToggleMenu {
            menu: Menu::AgentRow {
                session: index,
                spot: RenameSpot::Row,
            },
            anchor: anchor.clone(),
            window: window.window_handle().window_id(),
        });
    })
}

/// A row's box, in the colours of the selected row or of the others.
pub(super) fn row_box(id: &str, selection: Selection) -> Stateful<Div> {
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
pub(super) fn ringed(row: Stateful<Div>) -> Stateful<Div> {
    row.focus(|style| {
        style
            .border_2()
            .border_color(rgb(theme::colors().text))
            .py(theme::scaled(ROW_PADDING) - px(RING))
            .pl(px(ROW_LEFT - RING))
            .pr(px(ROW_RIGHT - RING))
    })
}

/// The title above the summary line, in the space beside the status dot.
fn session_text(snapshot: &AgentSnapshot, row: &Row) -> Div {
    theme::column()
        .flex_1()
        .min_w_0()
        .child(title_line(snapshot, row))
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
            name: self.default_name(index),
            unread: self.is_unread(index),
        };
        let field = self.rename_field(index, RenameSpot::Row);
        let renaming = field.is_some();
        let text = match field {
            // While it is renamed the row is no button: keys and presses go to the field.
            Some(field) => theme::column()
                .flex_1()
                .min_w_0()
                .child(rename_element(&cx.entity(), field))
                .child(summary_line(snapshot)),
            None => session_text(snapshot, &row),
        };
        let content = row_box(&row.id, selection)
            .child(status_dot(snapshot.status))
            .child(text)
            .child(self.close_button(&row, snapshot.status, cx))
            .child(measured(row.id.clone(), !self.closing(cx), &self.controls));
        if renaming {
            return content.into_any_element();
        }
        let content = content.on_mouse_down(MouseButton::Right, row_menu(index, row.id, cx));
        let select = Rc::new(
            move |list: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
                list.select_and_focus(index, window, cx);
            },
        );
        ringed(pressable(content, theme::colors().text, cx, select)).into_any_element()
    }

    /// Pressing a row selects its session and moves the keyboard focus into it; a chat's brings
    /// its window to the front instead.
    fn select_and_focus(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if index >= self.project_count() {
            return self.show_chat(index, cx);
        }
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

#[cfg(all(test, feature = "test-support"))]
mod tests;
