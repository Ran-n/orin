// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:51.871861
//+ Revised: 	2026/11/24 07:49:08.429351
// -----------------------------------------------------------------------------

//! The find bar, at the right above the text, which it never covers: the query with "3 of 12", Aa, previous, next
//! and close; with Ctrl+H a second row to replace; with Ctrl+G a line field instead.

use super::{FindMode, FindState};
use crate::{
    assets::Icon,
    controls::{self, ControlSpec, Emphasis},
    editor::{Step, TextEditor},
    theme,
};
use gpui::{AnyElement, Context, Div, Entity, MouseButton, div, prelude::*, px, rgb};

const FIELD_WIDTH: f32 = 220.0;
/// The narrowest a field gets when the editor is narrow.
const MIN_FIELD_WIDTH: f32 = 48.0;
/// Room kept between the bar and the editor's edges.
const BAR_MARGIN: f32 = 16.0;

/// A button that steps through the matches.
struct StepButton {
    id: &'static str,
    label: &'static str,
    tooltip: &'static str,
    step: Step,
}

const PREVIOUS: StepButton = StepButton {
    id: "find-previous",
    label: "↑",
    tooltip: "Previous match (Shift+Enter)",
    step: Step::Previous,
};
const NEXT: StepButton = StepButton {
    id: "find-next",
    label: "↓",
    tooltip: "Next match (Enter)",
    step: Step::Next,
};

impl TextEditor {
    /// The bar, when it is open.
    pub fn find_bar(&self, cx: &mut Context<Self>) -> Option<Div> {
        let state = self.find.as_ref()?;
        let rows = self.bar_rows(state, cx);
        Some(self.bar_frame(cx).children(rows).child(controls::measured(
            "find-bar",
            controls::Availability::Enabled,
            &self.controls,
        )))
    }

    /// The bar's rows: the query and, when replacing, the replacement; or the line field alone.
    fn bar_rows(&self, state: &FindState, cx: &mut Context<Self>) -> Vec<AnyElement> {
        match state.mode {
            FindMode::GoToLine => vec![self.line_row(state)],
            FindMode::Find { replace } => {
                let mut rows = vec![self.query_row(state, cx)];
                rows.extend(replace.then(|| self.replace_row(state, cx)));
                rows
            }
        }
    }

    /// The bar's box at the top right of the editor. Never wider than the editor shows, so a narrow
    /// review keeps the whole bar in view.
    fn bar_frame(&self, cx: &mut Context<Self>) -> Div {
        let colors = theme::colors();
        let shown = f32::from(self.scroll.bounds().size.width) - BAR_MARGIN;
        theme::column()
            .flex_shrink_0()
            .ml_auto()
            .my_1()
            .mr_2()
            .when(shown > 0., |bar| bar.max_w(px(shown)))
            .p_1()
            .gap_1()
            .bg(rgb(colors.panel))
            .border_1()
            .border_color(rgb(colors.border))
            .rounded_md()
            .font_family(theme::interface_font())
            .text_size(theme::scaled(theme::SMALL_TEXT))
            .capture_key_down(cx.listener(Self::bar_key))
            // Clicks in the bar stay in the bar: they never move the editor's caret.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
    }

    fn query_row(&self, state: &FindState, cx: &mut Context<Self>) -> AnyElement {
        // In a narrow editor the buttons wrap under the field rather than leave the bar.
        theme::row()
            .flex_wrap()
            .gap_1()
            .child(field(&state.query))
            .child(count_label(state))
            .child(self.case_toggle(state, cx))
            .child(self.step_button(PREVIOUS, cx))
            .child(self.step_button(NEXT, cx))
            .child(self.close_button(cx))
            .into_any_element()
    }

    /// The "Aa" toggle that makes the search match case.
    fn case_toggle(&self, state: &FindState, cx: &mut Context<Self>) -> AnyElement {
        let emphasis = if state.case {
            Emphasis::Selected
        } else {
            Emphasis::Ghost
        };
        ControlSpec::new("find-case", &self.controls, cx)
            .tooltip("Match case")
            .emphasis(emphasis)
            .text("Aa", |view, _, cx| view.toggle_case(cx))
    }

    fn close_button(&self, cx: &mut Context<Self>) -> AnyElement {
        ControlSpec::new("find-close", &self.controls, cx)
            .tooltip("Close (Esc)")
            .icon(Icon::Close, |view, window, cx| view.close_find(window, cx))
    }

    fn step_button(&self, button: StepButton, cx: &mut Context<Self>) -> AnyElement {
        let step = button.step;
        ControlSpec::new(button.id, &self.controls, cx)
            .tooltip(button.tooltip)
            .emphasis(Emphasis::Ghost)
            .text(button.label, move |view, _, cx| view.step_match(step, cx))
    }

    fn replace_row(&self, state: &FindState, cx: &mut Context<Self>) -> AnyElement {
        let found = !state.matches.is_empty();
        theme::row()
            .gap_1()
            .child(field(&state.replacement))
            .child(
                ControlSpec::new("find-replace-one", &self.controls, cx)
                    .enabled(found)
                    .text("Replace", |view, _, cx| view.replace_current(cx)),
            )
            .child(
                ControlSpec::new("find-replace-all", &self.controls, cx)
                    .enabled(found)
                    .text("Replace all", |view, _, cx| view.replace_every(cx)),
            )
            .into_any_element()
    }

    fn line_row(&self, state: &FindState) -> AnyElement {
        let lines = self.line_count();
        theme::row()
            .gap_2()
            .child(
                div()
                    .text_color(rgb(theme::colors().muted))
                    .child(format!("Go to line (1–{lines})")),
            )
            .child(field(&state.query))
            .into_any_element()
    }
}

/// A one-line field in the bar.
fn field(editor: &Entity<TextEditor>) -> Div {
    let height = theme::metric(theme::CODE_LINE) + 2. * theme::metric(theme::CODE_PADDING);
    div()
        .w(theme::scaled(FIELD_WIDTH))
        .min_w(px(MIN_FIELD_WIDTH))
        .flex_shrink()
        .h(px(height))
        .bg(rgb(theme::colors().background))
        .border_1()
        .border_color(rgb(theme::colors().border))
        .rounded_sm()
        .child(editor.clone())
}

/// "3 of 12", or "No results" when the query finds nothing.
fn count_label(state: &FindState) -> Div {
    let text = match (state.current, state.matches.len()) {
        (_, 0) => "No results".to_owned(),
        (Some(index), count) => format!("{} of {count}", index + 1),
        (None, count) => format!("{count} found"),
    };
    div()
        .flex_shrink_0()
        .whitespace_nowrap()
        .text_color(rgb(theme::colors().muted))
        .child(text)
}
