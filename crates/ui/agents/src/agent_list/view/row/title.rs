/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 05:58:35.010906
+ Revised: 	2026/12/02 16:35:28.832757
*/

//! A row's first line: the session's task, or its name before it has one, and the model it runs.

use super::{Row, Selection};
use crate::{
    agent_list::{model_name, unread::unread_dot},
    theme,
};
use gpui::{Div, FontWeight, prelude::*, rgb};
use orin_agents::AgentSnapshot;

/// The narrowest the model beside the title gets, room for a few letters and "…".
pub(super) const LABEL_MIN: f32 = 40.0;
/// How much faster the model shrinks than the title: it gives way first, down to `LABEL_MIN`.
const LABEL_GIVES_WAY: f32 = 1_000.0;

/// The task, or before there is one the session's name ("Orin 1", "Chat 1"), with the model at the
/// right ("Opus 4.5"): every session is Orin, so the row doesn't say it again. When the row is
/// narrow the model gives way first, then the title; each ends with "…" where it is cut.
pub(super) fn title_line(snapshot: &AgentSnapshot, row: &Row) -> Div {
    let (index, selection) = (row.index, row.selection);
    let title = snapshot.task_title().unwrap_or_else(|| row.name.clone());
    let label = model_name(snapshot).map(|model| {
        agent_label(model).debug_selector(move || format!("agent-session-model-{index}"))
    });
    let unread = row
        .unread
        .then(|| unread_dot().debug_selector(move || format!("agent-session-unread-{index}")));
    let text =
        title_text(title, selection).when(row.unread, |text| text.font_weight(FontWeight::BOLD));
    theme::row()
        .gap_2()
        .min_w_0()
        .child(text.debug_selector(move || format!("agent-session-title-{index}")))
        .children(label)
        .children(unread)
}

/// The title, in the bright text colour while the row is selected.
fn title_text(title: String, selection: Selection) -> Div {
    let colors = theme::colors();
    let color = if selection == Selection::Selected {
        colors.text
    } else {
        colors.soft_text
    };
    theme::ellipsized(title).flex_grow().text_color(rgb(color))
}

/// The model, which shrinks before the title does, but not below a few letters.
fn agent_label(label: String) -> Div {
    let mut label = theme::ellipsized(label)
        .min_w(theme::scaled(LABEL_MIN))
        .text_right()
        .text_size(theme::scaled(theme::TINY_TEXT))
        .text_color(rgb(theme::colors().muted));
    label.style().flex_shrink = Some(LABEL_GIVES_WAY);
    label
}
