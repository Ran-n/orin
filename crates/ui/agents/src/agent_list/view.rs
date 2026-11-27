// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 17:28:14.881191
//+ Revised: 	2026/11/24 07:48:38.337904
// -----------------------------------------------------------------------------

//! The agents region: sessions grouped by what they need from the developer (Needs you, Working,
//! Ready), each group under a heading with its count, or a note while none runs. The selected
//! row is the conversation shown beside it.

mod row;

use super::{AgentList, order::group_rows};
use crate::{controls::reveals_focus, theme, widgets::empty_hint};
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

const NO_AGENTS: &str = "No agents yet. Start one with + New agent.";

/// Why a greyed-out agent can't start, and how to get it.
pub fn not_installed(provider: Provider) -> String {
    format!(
        "{} isn't installed. {}",
        provider.label(),
        provider.install_hint()
    )
}

pub fn short_label(provider: Provider) -> &'static str {
    match provider {
        Provider::Claude => "Claude",
        Provider::Codex => "Codex",
        Provider::Gemini => "Gemini",
    }
}

/// A group's small-caps heading and how many sessions it holds.
fn group_heading(group: AgentGroup, count: usize) -> Stateful<Div> {
    theme::row()
        .id(SharedString::from(format!(
            "agent-group-{}",
            group.title().to_lowercase().replace(' ', "-")
        )))
        .pt_2()
        .pb_1()
        .px_3()
        .gap_2()
        .text_size(theme::scaled(theme::TINY_TEXT))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(heading_color(group)))
        .child(group.title().to_uppercase())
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
        let Some(selected) = self.selected_session(cx) else {
            return theme::column()
                .child(empty_hint(NO_AGENTS))
                .into_any_element();
        };
        let list = theme::column()
            .id("agent-sessions")
            .flex_1()
            .overflow_y_scroll()
            .pb_1();
        reveals_focus(list, &self.scroll)
            .children(self.group_rows(selected, cx))
            .into_any_element()
    }
}

impl AgentList {
    /// Each group's heading, then the rows of its sessions, the selected one marked.
    fn group_rows(&self, selected: usize, cx: &Context<Self>) -> Vec<AnyElement> {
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
