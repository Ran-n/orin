/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 14:53:55.068452
+ Revised: 	2026/12/02 16:35:29.808794
*/

//! The chosen changed file's diff under its path, with the button that opens the file to edit, and
//! the diff's own keys: Up, Down, Page Up, Page Down, Home and End scroll it. Also the reason when
//! it couldn't be read, and a note when it matches the last commit again.

use super::{ChangedFile, ChangesEvent, ChangesView, render::slashed};
use crate::{
    assets::Icon,
    controls::{Availability, ControlSpec, focus_by_tab, scroll_for},
    keymap::{KeyStyle, label_for},
    theme,
    widgets::empty_state,
};
use gpui::{AnyElement, Context, Div, KeyDownEvent, Window, div, prelude::*, rgb};
use std::path::{Path, PathBuf};

const MATCHES_HEAD: &str = "No changes left: the file matches the last commit.";
const OPEN_ID: &str = "changes-open";
/// The list's key to open the marked file, in GPUI's form; Ctrl on macOS too.
const OPEN_KEY: &str = "ctrl-enter";
const DIFF_AREA_ID: &str = "changes-diff-area";

impl ChangesView {
    /// The chosen file's path, the button that opens it in an editable tab, Accept and Reject;
    /// under them, what Reject asks or why a decision failed.
    pub(super) fn diff_header(&self, file: &ChangedFile, cx: &Context<Self>) -> AnyElement {
        theme::column()
            .flex_shrink_0()
            .child(self.header_row(file, cx))
            .children(self.decision_line(file))
            .into_any_element()
    }

    fn header_row(&self, file: &ChangedFile, cx: &Context<Self>) -> Div {
        let colors = theme::colors();
        let openable = Availability::from(self.openable(&file.path, cx));
        theme::row()
            .flex_shrink_0()
            .h(theme::scaled(theme::HEADER_HEIGHT))
            .px_3()
            .gap_2()
            .border_t_1()
            .border_b_1()
            .border_color(rgb(colors.border))
            .child(diff_title(&file.path, openable))
            .child(self.open_button(file.path.clone(), openable, cx))
            .children(self.decision_controls(file, cx))
    }

    /// The button that opens the chosen file to edit, enabled while the file can be opened.
    fn open_button(&self, path: PathBuf, openable: Availability, cx: &Context<Self>) -> AnyElement {
        // A double click must not read the file twice.
        ControlSpec::new(OPEN_ID, &self.controls, cx)
            .enabled(openable)
            .single_press()
            .tooltip(open_hint(KeyStyle::current()))
            .text("Open file", move |_, _, cx| {
                cx.emit(ChangesEvent::Open(path.clone()))
            })
    }

    /// The diff; the reason it couldn't be read; or a note when nothing is left to show.
    pub(super) fn diff_body(&self, cx: &Context<Self>) -> AnyElement {
        if let Some(error) = &self.error {
            return error_note(error);
        }
        if self.diff_text.is_empty() {
            return empty_state(Icon::Check, MATCHES_HEAD);
        }
        self.diff_view(cx)
    }

    /// The diff, a tab stop of its own, which its scroll keys move.
    fn diff_view(&self, cx: &Context<Self>) -> AnyElement {
        div()
            .id(DIFF_AREA_ID)
            .flex_1()
            .min_h_0()
            .track_focus(&self.diff_focus)
            .on_key_down(cx.listener(Self::diff_key_down))
            .child(
                self.diff
                    .render("changes-diff")
                    .size_full()
                    .py_2()
                    .font_family(theme::code_font())
                    .text_size(theme::scaled(theme::TEXT_SIZE)),
            )
            .into_any_element()
    }

    /// Tab moves on from the diff as from any control; the scroll keys scroll it.
    pub(super) fn diff_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if focus_by_tab(event, window, cx) {
            return cx.stop_propagation();
        }
        if let Some(step) = scroll_for(&event.keystroke.key, event.keystroke.modifiers) {
            self.diff.scroll(step);
            cx.stop_propagation();
            cx.notify();
        }
    }
}

/// What the button says of itself, with the key that does the same from the list, in `style`.
fn open_hint(style: KeyStyle) -> String {
    let key = label_for(OPEN_KEY, style);
    format!("Open the file to edit it ({key})")
}

/// The chosen file's path, in the muted colour when it can be opened and dimmed when it can't.
fn diff_title(path: &Path, openable: Availability) -> Div {
    let colors = theme::colors();
    let color = if openable.is_enabled() {
        colors.soft_text
    } else {
        colors.disabled_text
    };
    theme::clipped(slashed(path))
        .flex_1()
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(color))
}

/// The reason the chosen file's diff couldn't be read, in the error colour.
fn error_note(error: &str) -> AnyElement {
    div()
        .id("changes-error")
        .p_3()
        .whitespace_normal()
        .text_color(rgb(theme::colors().error))
        .child(error.to_owned())
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{KeyStyle, open_hint};

    #[test]
    fn regression_the_open_button_shows_each_platforms_own_key() {
        // Windows' way of writing it was shown on macOS too.
        assert!(open_hint(KeyStyle::Mac).ends_with("(⌃Enter)"));
        assert!(open_hint(KeyStyle::Words).ends_with("(Ctrl+Enter)"));
    }
}
