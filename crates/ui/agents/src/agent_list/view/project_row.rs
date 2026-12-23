/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 17:25:39.611424
+ Revised: 	2026/12/23 17:25:39.611424
*/

//! The open projects at the top of the agents region, one row each: what its agents do as a dot
//! and in words, its folder's name, a dot for news, and × to close it. Pressing a row shows that
//! project.

use super::{
    Selection, heading,
    row::{ringed, row_box, state_dot},
};
use crate::{
    agent_list::{
        AgentList, AgentListEvent,
        projects::{ProjectRow, ProjectState},
        unread::unread_dot,
    },
    assets::Icon,
    controls::{ControlSpec, hint, measured, pressable},
    shared::SharedAccess,
    theme,
};
use gpui::{AnyElement, Context, Div, FontWeight, SharedString, prelude::*, rgb};
use std::rc::Rc;

/// The heading of the open projects.
const PROJECTS: &str = "Projects";

/// The name, bright for the project shown and bold with news.
fn name(row: &ProjectRow) -> Div {
    let colors = theme::colors();
    let color = if row.shown {
        colors.text
    } else {
        colors.soft_text
    };
    theme::ellipsized(row.name.clone())
        .flex_grow()
        .text_color(rgb(color))
        .when(row.unread, |name| name.font_weight(FontWeight::BOLD))
}

/// What its agents do, in the warning colour when one needs the user.
fn state(row: &ProjectRow) -> Div {
    let colors = theme::colors();
    let color = match row.state {
        ProjectState::NeedsYou(_) => colors.warning,
        _ => colors.muted,
    };
    theme::row()
        .flex_shrink_0()
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(color))
        .child(row.state.label())
}

impl AgentList {
    /// The projects' heading, then a row each; none while fewer than two are open.
    pub(super) fn project_section(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        let rows = self.project_rows(cx);
        if rows.is_empty() {
            return Vec::new();
        }
        let heading = heading(PROJECTS, rows.len()).into_any_element();
        let rows = rows.iter().enumerate();
        let rows = rows.map(|(index, row)| self.project_row(index, row, cx));
        std::iter::once(heading).chain(rows).collect()
    }

    fn project_row(&self, index: usize, row: &ProjectRow, cx: &Context<Self>) -> AnyElement {
        let id = format!("project-row-{index}");
        let selection = if row.shown {
            Selection::Selected
        } else {
            Selection::Unselected
        };
        let content = row_box(&id, selection)
            .tooltip(hint(row.path.display().to_string()))
            .child(state_dot(
                row.state.color(),
                matches!(row.state, ProjectState::Working(_)).into(),
            ))
            .child(name(row))
            .child(state(row))
            .children(row.unread.then(unread_dot))
            .child(self.close_project_button(index, row, cx))
            .child(measured(id, !self.closing(cx), &self.controls));
        let path = row.path.clone();
        let show = Rc::new(
            move |_: &mut Self, _: &mut gpui::Window, cx: &mut Context<Self>| {
                cx.emit(AgentListEvent::ShowProject(path.clone()));
            },
        );
        ringed(pressable(content, theme::colors().text, cx, show)).into_any_element()
    }

    /// × as on a session's row: shown on the project shown, on the others under the pointer or
    /// the keyboard.
    fn close_project_button(
        &self,
        index: usize,
        row: &ProjectRow,
        cx: &Context<Self>,
    ) -> AnyElement {
        let control = ControlSpec::new(format!("close-project-{index}"), &self.controls, cx)
            .enabled(!self.closing(cx))
            .single_press()
            .tooltip("Close project (stops its agents and terminal)");
        let control = if row.shown {
            control
        } else {
            control.revealed_in(SharedString::from(format!("project-row-{index}")))
        };
        let path = row.path.clone();
        control.icon(Icon::Close, move |_, _, cx| {
            cx.emit(AgentListEvent::CloseProject(path.clone()))
        })
    }
}
