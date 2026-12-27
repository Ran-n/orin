/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 04:27:13.989934
+ Revised: 	2026/12/27 04:03:55.645678
*/

//! Accept and Reject under one finished change's diff, the question Reject asks, and what the
//! developer decided: "Accepted", "Rejected" (the diff struck through) or why Reject didn't happen.
//!
//! Doesn't own: what the buttons do (`agent_view/undo.rs`).

use super::diff_block::DiffAt;
use crate::{
    agent_view::{
        AgentView,
        undo::{ChangeKey, Mark},
    },
    controls::{Availability, ControlSpec, Emphasis},
    texts::changes as texts,
    theme,
};
use gpui::{AnyElement, Context, Div, StrikethroughStyle, Styled, div, prelude::*, px, rgb};

impl AgentView {
    /// The row under the change `at`: only once its call has finished, so its edit is written.
    pub(super) fn diff_decision(&self, at: DiffAt, cx: &Context<Self>) -> Option<AnyElement> {
        if !at.finished() {
            return None;
        }
        let key = at.key();
        let row = decision_row();
        let row = match self.change_mark(&key) {
            Some(Mark::Accepted) => row.child(quiet(texts::accepted())),
            Some(Mark::Rejected) => row.child(quiet(texts::rejected())),
            Some(Mark::Busy) => row.child(quiet(texts::undoing())),
            Some(Mark::Asking) => row
                .child(
                    div()
                        .text_color(rgb(theme::colors().text))
                        .child(texts::undo_question()),
                )
                .child(self.undo_button(key.clone(), cx))
                .child(self.cancel_button(key, cx)),
            Some(Mark::Note(note)) => self.choices(row, key, cx).child(
                div()
                    .text_color(rgb(theme::colors().error))
                    .child(note.clone()),
            ),
            None => self.choices(row, key, cx),
        };
        Some(row.into_any_element())
    }

    /// Accept and Reject, at the start of `row`.
    fn choices(&self, row: Div, key: ChangeKey, cx: &Context<Self>) -> Div {
        row.child(self.accept_button(key.clone(), cx))
            .child(self.reject_button(key, cx))
    }

    fn accept_button(&self, key: ChangeKey, cx: &Context<Self>) -> AnyElement {
        ControlSpec::new(control_id("accept", &key), &self.controls, cx)
            .single_press()
            .tooltip(texts::about_accept())
            .text(texts::accept(), move |view, _, cx| {
                view.accept_change(key.clone(), cx)
            })
    }

    fn reject_button(&self, key: ChangeKey, cx: &Context<Self>) -> AnyElement {
        let refusal = self.reject_refusal(&key);
        ControlSpec::new(control_id("reject", &key), &self.controls, cx)
            .enabled(Availability::from(refusal.is_none()))
            .single_press()
            .tooltip(refusal.unwrap_or_else(texts::about_reject))
            .text(texts::reject(), move |view, _, cx| {
                view.ask_reject(key.clone(), cx)
            })
    }

    fn undo_button(&self, key: ChangeKey, cx: &Context<Self>) -> AnyElement {
        ControlSpec::new(control_id("undo", &key), &self.controls, cx)
            .emphasis(Emphasis::Danger)
            .single_press()
            .text(texts::undo(), move |view, _, cx| {
                view.confirm_reject(key.clone(), cx)
            })
    }

    fn cancel_button(&self, key: ChangeKey, cx: &Context<Self>) -> AnyElement {
        ControlSpec::new(control_id("cancel", &key), &self.controls, cx)
            .text(orin_i18n::common::cancel(), move |view, _, cx| {
                view.cancel_reject(&key, cx)
            })
    }

    /// Whether the change `at` was undone, so its diff is drawn struck through.
    pub(super) fn is_rejected(&self, at: DiffAt) -> bool {
        self.decisions.is_rejected(&at.key())
    }
}

/// A rejected change's lines: struck through in the deleted colour, at half strength.
pub(super) fn struck(body: gpui::Stateful<Div>) -> gpui::Stateful<Div> {
    let mut body = body.opacity(0.5);
    body.text_style()
        .get_or_insert_with(Default::default)
        .strikethrough = Some(StrikethroughStyle {
        thickness: px(1.),
        color: Some(rgb(theme::colors().git.deleted).into()),
    });
    body
}

/// The controls' ids, which the keyboard and the test driver reach them by.
pub fn control_id(action: &str, key: &ChangeKey) -> String {
    format!("change-{action}-{}-{}", key.call, key.number)
}

fn decision_row() -> Div {
    theme::row()
        .flex_wrap()
        .items_center()
        .gap_2()
        .px_2()
        .py_1()
        .border_t_1()
        .border_color(rgb(theme::colors().border))
        .text_size(theme::scaled(theme::SMALL_TEXT))
}

fn quiet(text: &'static str) -> Div {
    div().text_color(rgb(theme::colors().muted)).child(text)
}
