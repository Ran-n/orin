// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 16:03:25.391493
//+ Revised: 	2026/11/24 11:25:48.938068
// -----------------------------------------------------------------------------

//! Workbench's editor region: per group, a tab per open file (a diff tab reads "<file>
//! (changes)"), a breadcrumb under them and the open file below; split down, the second group
//! sits under the first, split right beside it; and the agents column.

mod agents_column;
mod breadcrumb;
mod conversation_tabs;
mod groups;
mod tabs;

pub use conversation_tabs::ConversationTabs;

use crate::{
    layout::empty_hint, regions::RegionParts, shared::SharedAccess, theme, workspace::Workspace,
};
use gpui::{AnyElement, Context, Div, MouseButton, div, prelude::*, rgb};
use orin_settings::SplitDirection;

const NO_FILE: &str = "Open a file from the Explorer.";

/// The box around the second group, which draws the border between the groups.
fn group_frame() -> Div {
    div()
        .flex()
        .flex_1()
        .min_h_0()
        .min_w_0()
        .border_color(rgb(theme::colors().border))
}

/// The second group below the first: a border along its top.
fn group_line_above() -> Div {
    group_frame().flex_col().border_t_1()
}

/// The second group beside the first: a border along its left.
fn group_line_beside() -> Div {
    group_frame().border_l_1()
}

impl Workspace {
    pub(super) fn editor_parts(&self, cx: &Context<Self>) -> RegionParts {
        let split = self.settings(cx).layout.workbench.groups.split;
        let (header, body) = match split {
            None => (self.group_strip_items(0, cx), self.group_body(0, cx)),
            Some(SplitDirection::Down) => (self.group_strip_items(0, cx), self.stacked_groups(cx)),
            Some(SplitDirection::Right) => (
                vec![div().flex_1().into_any_element()],
                self.side_by_side_groups(cx),
            ),
        };
        RegionParts {
            header,
            body,
            panel_ground: false,
        }
    }

    /// The first group above the second, with the border between them.
    fn stacked_groups(&self, cx: &Context<Self>) -> AnyElement {
        let second = theme::column()
            .flex_1()
            .min_h_0()
            .child(self.group_strip(1, cx))
            .child(self.group_body(1, cx));
        theme::column()
            .size_full()
            .child(self.group_body(0, cx))
            .child(group_line_above().child(second))
            .into_any_element()
    }

    /// The first group beside the second, with the border between them.
    fn side_by_side_groups(&self, cx: &Context<Self>) -> AnyElement {
        let group = |index: usize| {
            theme::column()
                .flex_1()
                .min_w_0()
                .child(self.group_strip(index, cx))
                .child(self.group_body(index, cx))
        };
        div()
            .flex()
            .size_full()
            .child(group(0))
            .child(group_line_beside().child(group(1)))
            .into_any_element()
    }

    /// `group`'s tabs as a strip of its own (for the groups not in the region header).
    fn group_strip(&self, group: usize, cx: &Context<Self>) -> AnyElement {
        let colors = theme::colors();
        theme::row()
            .flex_shrink_0()
            .h(theme::scaled(theme::HEADER_HEIGHT))
            .pr_1()
            .bg(rgb(colors.panel))
            .border_b_1()
            .border_color(rgb(colors.border))
            .children(self.group_strip_items(group, cx))
            .into_any_element()
    }

    /// The group's content, under a click anywhere in it that focuses the group.
    fn group_body(&self, group: usize, cx: &Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |view, _, _, cx| view.focus_group(group, cx)),
            )
            .child(self.group_content(group, cx))
            .into_any_element()
    }

    /// The conversation in the first group when it is shown, else the group's file below its
    /// breadcrumb, else the invitation to open one.
    fn group_content(&self, group: usize, cx: &Context<Self>) -> AnyElement {
        if group == 0 && self.showing_conversation(cx) {
            return div()
                .size_full()
                .flex()
                .flex_col()
                .child(self.conversation.clone())
                .into_any_element();
        }
        if self.settings(cx).document_file(group).is_none() {
            return empty_hint(NO_FILE);
        }
        theme::column()
            .size_full()
            .child(self.breadcrumb(group, cx))
            .child(self.code_area(group))
            .into_any_element()
    }

    /// The group's editor or diff, filling the space under its breadcrumb.
    fn code_area(&self, group: usize) -> Div {
        // A column, so the view takes this height instead of its whole text's.
        theme::column()
            .flex_1()
            .child(self.code_view_for(group).clone())
    }
}
