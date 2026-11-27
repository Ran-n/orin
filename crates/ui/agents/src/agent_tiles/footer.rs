// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 12:00:00.000000
//+ Revised: 	2026/11/27 00:00:16.486198
// -----------------------------------------------------------------------------

//! A tile's footer: the approval it waits on, with what would run and its choices, the first line of its failure,
//! or its summary line (provider, changed files, turn time).

use super::{AgentTile, Asked, elapsed_label, look::text_line};
use crate::{
    agent_list::short_label,
    agent_panels::{ChoiceSet, choice_buttons},
    controls::hint,
    theme,
};
use gpui::{AnyElement, Context, Div, SharedString, Stateful, div, prelude::*, rgb};

impl AgentTile {
    pub(super) fn footer(&self, cx: &Context<Self>) -> AnyElement {
        if let Some(asked) = &self.shown.permission {
            return self.permission_footer(asked, cx);
        }
        if let Some(error) = &self.shown.error {
            return text_line(error, theme::SMALL_TEXT, theme::colors().error).into_any_element();
        }
        self.summary_line()
    }

    /// The approval the agent waits on, with its choices as buttons.
    fn permission_footer(&self, asked: &Asked, cx: &Context<Self>) -> AnyElement {
        let prefix = format!("tile-{}-permission", self.index);
        let set = ChoiceSet {
            request: &asked.request,
            prefix: &prefix,
            controls: &self.controls,
        };
        let choices = choice_buttons(&set, cx, |tile: &mut Self, request, option, cx| {
            tile.agent
                .update(cx, |view, cx| view.permission(request, option, cx));
        });
        theme::column()
            .gap_1()
            .child(question(asked, format!("{prefix}-question")))
            .child(theme::row().flex_wrap().gap_1().children(choices))
            .into_any_element()
    }

    /// Provider · N files · turn time.
    fn summary_line(&self) -> AnyElement {
        let mut parts = vec![short_label(self.shown.provider).to_owned()];
        parts.push(match self.shown.files {
            1 => "1 file".to_owned(),
            files => format!("{files} files"),
        });
        if let Some(started) = self.shown.turn_started {
            // A clock set back makes the start lie ahead: the turn then reads as just begun.
            parts.push(elapsed_label(started.elapsed().unwrap_or_default()));
        }
        text_line(&parts.join(" · "), theme::TINY_TEXT, theme::colors().muted).into_any_element()
    }
}

/// The approval's title in the warning colour, then the first line of what it would run, each on
/// one clipped line, and how many lines follow. The tooltip has the request's lines as the
/// conversation's details keep them (a capped number, each cut to a length, and how many more);
/// the whole request is in the agent's conversation.
fn question(asked: &Asked, id: String) -> Stateful<Div> {
    let colors = theme::colors();
    let title = &asked.request.title;
    let whole = std::iter::once(title)
        .chain(&asked.details)
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join("\n");
    theme::column()
        .id(SharedString::from(id))
        .child(text_line(title, theme::SMALL_TEXT, colors.warning))
        .children(first_detail(asked))
        .tooltip(hint(whole))
}

/// The first line of what the approval would run, clipped, then how many lines follow it.
fn first_detail(asked: &Asked) -> Option<Div> {
    let first = asked.details.first()?;
    let line = text_line(first, theme::SMALL_TEXT, theme::colors().soft_text);
    Some(
        line.font_family(theme::code_font())
            .gap_1()
            .children(more_lines(asked.more)),
    )
}

/// "+2 more", never clipped, so one line never passes for all that would run.
fn more_lines(more: usize) -> Option<Div> {
    let note = format!("+{more} more");
    (more > 0).then(|| {
        div()
            .debug_selector(|| note.clone())
            .flex_shrink_0()
            .font_family(theme::interface_font())
            .text_color(rgb(theme::colors().warning))
            .child(note)
    })
}
