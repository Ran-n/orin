/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 17:28:14.881191
+ Revised: 	2026/12/27 04:04:00.537190
*/

//! The agents region: the open projects when there are several, then the shown one's sessions grouped by what they need from the developer (Needs
//! you, Working, Ready), then the chats, each group under a heading with its count, or a note while
//! none runs. The selected row is the conversation shown beside it; a chat's row brings its window
//! to the front.

mod project_row;
mod row;

use super::{AgentList, order::group_rows, session_name};
use crate::{
    controls::reveals_focus,
    texts::{launch, sessions},
    theme,
    widgets::empty_hint,
};
use gpui::{AnyElement, Context, Div, FontWeight, SharedString, Stateful, Window, prelude::*, rgb};
use orin_agents::{AgentGroup, Provider};

/// Whether a row is the session shown beside the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Selection {
    Selected,
    Unselected,
}

impl Selection {
    /// The selection of the row at `index` when the session at `selected` is shown.
    fn of(index: usize, selected: usize) -> Self {
        if index == selected {
            Self::Selected
        } else {
            Self::Unselected
        }
    }
}

/// Why a greyed-out agent can't start, and how to get it.
pub fn not_installed(provider: Provider) -> String {
    launch::engine_missing(provider.label(), provider.install_hint())
}

/// A group's small-caps heading and how many sessions it holds.
fn group_heading(group: AgentGroup, count: usize) -> Stateful<Div> {
    let id = match group {
        AgentGroup::NeedsYou => "needs-you",
        AgentGroup::Working => "working",
        AgentGroup::Ready => "ready",
    };
    heading(id, (group.title(), count)).text_color(rgb(heading_color(group)))
}

/// A heading in small caps reading `title`, with `count` beside it, muted; `id` names it in every
/// language.
fn heading(id: &str, (title, count): (&str, usize)) -> Stateful<Div> {
    theme::row()
        .id(SharedString::from(format!("agent-group-{id}")))
        .pt_2()
        .pb_1()
        .px_3()
        .gap_2()
        .text_size(theme::scaled(theme::TINY_TEXT))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(theme::colors().muted))
        .child(title.to_uppercase())
        .child(count.to_string())
}

/// "Needs you" stands out in the warning colour; the other headings are muted.
fn heading_color(group: AgentGroup) -> u32 {
    let colors = theme::colors();
    if group == AgentGroup::NeedsYou {
        colors.warning
    } else {
        colors.muted
    }
}

impl Render for AgentList {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.drawn = Some(std::time::Instant::now());
        let projects = self.project_section(cx);
        if self.agents.is_empty() && projects.is_empty() {
            return theme::column()
                .child(empty_hint(sessions::no_sessions()))
                .into_any_element();
        }
        let none = self
            .agents
            .is_empty()
            .then(|| empty_hint(sessions::no_sessions()));
        let list = theme::column()
            .id("agent-sessions")
            .flex_1()
            .overflow_y_scroll()
            .pb_1();
        reveals_focus(list, &self.scroll)
            .children(projects)
            .children(none)
            .children(self.group_rows(cx))
            .children(self.chat_rows(cx))
            .into_any_element()
    }
}

impl AgentList {
    /// What a session goes by before it has a task: "Orin 2" in the project, "Chat 1" as a chat.
    pub(super) fn default_name(&self, index: usize) -> String {
        let projects = self.project_count();
        match index.checked_sub(projects) {
            Some(chat) => sessions::chat(chat + 1),
            None => session_name(index),
        }
    }

    /// The chats' heading, then a row per chat; none while no chat is open.
    fn chat_rows(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        let rows: Vec<AnyElement> = self
            .chat_sessions()
            .map(|(index, _)| self.session_row(index, Selection::Unselected, cx))
            .collect();
        if rows.is_empty() {
            return rows;
        }
        let heading = heading("chats", (sessions::chats(), rows.len())).into_any_element();
        std::iter::once(heading).chain(rows).collect()
    }

    /// Each group's heading, then the rows of its sessions, the selected one marked.
    fn group_rows(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        let Some(selected) = self.selected_session(cx) else {
            return Vec::new();
        };
        let mut rows: Vec<AnyElement> = Vec::new();
        for (group, indices) in group_rows(&self.statuses(cx)) {
            rows.push(group_heading(group, indices.len()).into_any_element());
            rows.extend(
                indices
                    .into_iter()
                    .map(|index| self.session_row(index, Selection::of(index, selected), cx)),
            );
        }
        rows
    }
}
