/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 17:25:40.033663
+ Revised: 	2026/12/27 04:09:32.312120
*/

//! The open projects as a strip of tabs, for the layouts that don't draw the agents list: on top of
//! Mission control and of Workbench's agents column. A tab shows its project; its × closes it.

use super::{
    press::press_row,
    tab_look::{TAB_PADDING, TabState, status_dot, strip_tab_box, tab_name},
    tab_strip::StripTab,
};
use crate::{
    agent_list::{
        projects::{ProjectRow, ProjectState},
        unread::unread_dot,
    },
    assets::Icon,
    controls::{ControlSpec, hint, measured},
    shared::SharedAccess,
    texts::tabs as texts,
    theme,
    workspace::Workspace,
};
use gpui::{AnyElement, Context, Div, SharedString, prelude::*, rgb};

/// What a project's agents do, for a tab: only when they work or need the user, since the dot
/// says the rest.
fn state(row: &ProjectRow) -> Option<Div> {
    let colors = theme::colors();
    let color = match row.state {
        ProjectState::NeedsYou(_) => colors.warning,
        ProjectState::Working(_) => colors.muted,
        _ => return None,
    };
    let said = theme::row()
        .flex_shrink_0()
        .text_size(theme::scaled(theme::TINY_TEXT))
        .text_color(rgb(color))
        .child(row.state.label());
    Some(said)
}

/// A bar of tabs across the width it is given.
pub(super) fn tab_bar() -> Div {
    let colors = theme::colors();
    theme::row()
        .flex_shrink_0()
        .w_full()
        .bg(rgb(colors.panel))
        .border_b_1()
        .border_color(rgb(colors.border))
}

impl Workspace {
    /// The tabs in a bar of their own; none while fewer than two projects are open.
    pub fn project_strip(&self, cx: &Context<Self>) -> Option<Div> {
        Some(tab_bar().child(self.project_tabs(cx)?))
    }

    /// The tabs alone, for a bar that is there already.
    pub(super) fn project_tabs(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let rows = self.agent_list.read(cx).project_rows(cx);
        if rows.is_empty() {
            return None;
        }
        let tabs = rows.iter().enumerate();
        let tabs = tabs.map(|(index, row)| self.project_tab(index, row, cx));
        let strip = self.tab_strips.projects.row("project-tabs", tabs.collect());
        Some(strip.into_any_element())
    }

    fn project_tab(&self, index: usize, row: &ProjectRow, cx: &Context<Self>) -> StripTab {
        let id = format!("project-tab-{index}");
        let open = TabState::from(row.shown);
        let tooltip = format!("{} · {}", row.path.display(), row.state.label());
        let element = strip_tab_box(SharedString::from(id.clone()), open)
            .tooltip(hint(tooltip))
            .child(status_dot(row.state.color()))
            .children(row.unread.then(unread_dot))
            .child(tab_name(row.name.clone(), open))
            .children(state(row))
            .child(self.close_project_tab(index, row, cx))
            .child(measured(id, !self.closing(cx), &self.controls));
        let path = row.path.clone();
        let element = press_row(element, TAB_PADDING, cx, move |view, _, cx| {
            view.open_project(path.clone(), cx)
        });
        StripTab {
            key: row.path.display().to_string(),
            state: open,
            element: element.into_any_element(),
        }
    }

    fn close_project_tab(&self, index: usize, row: &ProjectRow, cx: &Context<Self>) -> AnyElement {
        let path = row.path.clone();
        ControlSpec::new(format!("close-project-tab-{index}"), &self.controls, cx)
            .single_press()
            .enabled(!self.closing(cx))
            .tooltip(texts::close_project())
            .icon(Icon::Close, move |view, _, cx| {
                cx.stop_propagation();
                view.close_project_at(&path, cx);
            })
    }
}
