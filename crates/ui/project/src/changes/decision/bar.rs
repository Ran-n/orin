/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 01:24:47.524919
+ Revised: 	2026/12/02 16:35:29.746308
*/

//! The decision bar as drawn: Accept and Reject beside Open file, the question Reject asks with
//! Undo changes and Cancel, the note on a failed decision, and "Accepted" on a row.

use super::Decision;
use crate::changes::{ChangedFile, ChangesView, Tracking, render::slashed};
use crate::{
    controls::{Availability, ControlSpec, Emphasis},
    theme,
};
use gpui::{AnyElement, Context, Div, div, prelude::*, rgb};
use std::path::Path;

const ACCEPT_GIT: &str = "Stage this file in Git";
const ACCEPT_PLAIN: &str = "Mark this file reviewed";
const REJECT: &str = "Undo this agent's changes to the file";
const NO_EDITS: &str = "The agent didn't report what it changed in this file";
const ACCEPTED: &str = "Accepted";

impl ChangesView {
    /// "Accepted", in place of a row's counts.
    pub(in crate::changes) fn accepted_cell() -> Div {
        div()
            .flex_shrink_0()
            .text_size(theme::scaled(theme::SMALL_TEXT))
            .text_color(rgb(theme::colors().muted))
            .child(ACCEPTED)
    }

    /// Accept and Reject for the chosen file, or the question Reject asks.
    pub(in crate::changes) fn decision_controls(
        &self,
        file: &ChangedFile,
        cx: &Context<Self>,
    ) -> Vec<AnyElement> {
        if self.decision == Decision::Asking {
            return vec![
                self.confirm_button(file.clone(), cx),
                self.cancel_button(cx),
            ];
        }
        vec![
            self.accept_button(file.clone(), cx),
            self.reject_button(file, cx),
        ]
    }

    /// The question Reject asks, or the note on the last decision, under the file's path.
    pub(in crate::changes) fn decision_line(&self, file: &ChangedFile) -> Option<AnyElement> {
        let colors = theme::colors();
        let (text, color) = match &self.decision {
            Decision::Asking => (ask_text(&file.path), colors.text),
            Decision::Note(note) => (note.clone(), colors.error),
            Decision::Idle | Decision::Busy => return None,
        };
        Some(
            div()
                .id("changes-decision")
                .flex_shrink_0()
                .px_3()
                .py_1()
                .whitespace_normal()
                .text_size(theme::scaled(theme::SMALL_TEXT))
                .text_color(rgb(color))
                .child(text)
                .into_any_element(),
        )
    }

    fn accept_button(&self, file: ChangedFile, cx: &Context<Self>) -> AnyElement {
        let tooltip = match self.tracking() {
            Tracking::Git => ACCEPT_GIT,
            Tracking::Untracked => ACCEPT_PLAIN,
        };
        let enabled = self.decidable(&file, cx).is_ok() && !self.accepted(&file);
        ControlSpec::new("changes-accept", &self.controls, cx)
            .emphasis(Emphasis::Primary)
            .enabled(Availability::from(enabled))
            .single_press()
            .tooltip(tooltip)
            .text("Accept", move |view, _, cx| view.accept(file.clone(), cx))
    }

    fn reject_button(&self, file: &ChangedFile, cx: &Context<Self>) -> AnyElement {
        let refusal = self.decidable(file, cx).err().or_else(|| {
            let revertible = self.agent.as_ref()?.revertible.contains(&file.reported);
            (!revertible).then_some(NO_EDITS)
        });
        ControlSpec::new("changes-reject", &self.controls, cx)
            .emphasis(Emphasis::Danger)
            .enabled(Availability::from(refusal.is_none()))
            .single_press()
            .tooltip(refusal.unwrap_or(REJECT))
            .text("Reject", |view, _, cx| {
                view.decision = Decision::Asking;
                cx.notify();
            })
    }

    fn confirm_button(&self, file: ChangedFile, cx: &Context<Self>) -> AnyElement {
        ControlSpec::new("changes-undo", &self.controls, cx)
            .emphasis(Emphasis::Danger)
            .single_press()
            .text("Undo changes", move |view, _, cx| {
                view.ask_undo(file.clone(), cx)
            })
    }

    fn cancel_button(&self, cx: &Context<Self>) -> AnyElement {
        ControlSpec::new("changes-undo-cancel", &self.controls, cx).text("Cancel", |view, _, cx| {
            view.decision = Decision::Idle;
            cx.notify();
        })
    }
}

pub(super) fn ask_text(path: &Path) -> String {
    format!("Undo this agent's changes to {}?", slashed(path))
}
