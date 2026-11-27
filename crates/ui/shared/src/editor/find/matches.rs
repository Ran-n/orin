// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:52.082664
//+ Revised: 	2026/11/24 07:49:08.809364
// -----------------------------------------------------------------------------

//! The matches of the find query: recomputing them, stepping through them, and the case toggle.

use super::FindMode;
use crate::editor::{Step, TextEditor};
use gpui::Context;
use orin_editor::{Case, matches};
use std::ops::Range;

impl TextEditor {
    /// Recompute the matches for the query, and the one at or after the selection.
    pub fn refresh_matches(&mut self, cx: &mut Context<Self>) {
        self.find_matches(cx);
        cx.notify();
    }

    /// Recompute the matches when the text changed since they were found (typing with the bar
    /// open, undo, a replacement). Asks for no redraw, so rendering can call it.
    pub(in crate::editor) fn renew_matches(&mut self, cx: &Context<Self>) {
        let revision = self.buffer().revision();
        if self
            .find
            .as_ref()
            .is_some_and(|state| state.found_in != revision)
        {
            self.find_matches(cx);
        }
    }

    fn find_matches(&mut self, cx: &Context<Self>) {
        let found = self.found_now(cx);
        let start = self.buffer().selection().start;
        let revision = self.buffer().revision();
        let Some(state) = self.find.as_mut() else {
            return;
        };
        state.current = found
            .iter()
            .position(|found| found.start >= start)
            .or_else(|| (!found.is_empty()).then_some(0));
        state.matches = found;
        state.found_in = revision;
    }

    /// Where the query is in the text now.
    fn found_now(&self, cx: &Context<Self>) -> Vec<Range<usize>> {
        let Some(state) = &self.find else {
            return Vec::new();
        };
        if state.mode == FindMode::GoToLine {
            return Vec::new();
        }
        let case = if state.case {
            Case::Sensitive
        } else {
            Case::Insensitive
        };
        let query = state.query.read(cx).buffer().text();
        matches(self.buffer().text(), query, case)
    }

    /// Step to the next (or previous) match, wrapping, and select it.
    pub fn step_match(&mut self, step: Step, cx: &mut Context<Self>) {
        self.renew_matches(cx);
        let Some(state) = self.find.as_mut() else {
            return;
        };
        let count = state.matches.len();
        if count == 0 {
            return;
        }
        state.current = Some(match (state.current, step) {
            (Some(index), Step::Next) => (index + 1) % count,
            (Some(index), Step::Previous) => (index + count - 1) % count,
            (None, _) => 0,
        });
        self.select_current(cx);
    }

    pub(super) fn select_current(&mut self, cx: &mut Context<Self>) {
        let found = self
            .find
            .as_ref()
            .and_then(|state| state.matches.get(state.current?).cloned());
        if let Some(found) = found {
            self.anchor = found.start;
            self.select(found, cx);
        }
    }

    pub fn toggle_case(&mut self, cx: &mut Context<Self>) {
        if let Some(state) = self.find.as_mut() {
            state.case = !state.case;
        }
        let query = self.query_text(cx).unwrap_or_default();
        self.remember_find(query, cx);
        self.refresh_matches(cx);
        self.select_current(cx);
    }
}
