// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:42.093671
//+ Revised: 	2026/11/25 19:51:06.841958
// -----------------------------------------------------------------------------

//! The editor's element: a scrolling canvas sized to its text, with the find bar
//! above it and an error strip below.

use super::{TextEditor, paint};
use crate::{controls, theme, widgets::error_strip};
use gpui::{Context, Div, MouseButton, SharedString, Stateful, Window, div, prelude::*, px, rgb};

/// Room kept below a file's last line, so there is somewhere to click.
const FILE_ROOM_BELOW: f32 = 48.0;
const MIN_FILE_HEIGHT: f32 = 110.0;

/// A prompt is a message to an agent, written in the interface font like the replies; a file is
/// drawn in the code font on the window's background.
impl Render for TextEditor {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.drawn_scale.keep_place(&self.scroll);
        self.measure_text();
        self.renew_matches(cx);
        let prompt = self.document().is_none();
        let column = theme::column()
            .id(SharedString::from(self.id.clone()))
            .relative()
            .size_full()
            .min_h_0()
            .when(!prompt, |editor| editor.bg(rgb(theme::colors().background)))
            .font_family(if prompt {
                theme::interface_font()
            } else {
                theme::code_font()
            })
            .text_size(theme::scaled(theme::CODE_TEXT));
        self.with_handlers(column, cx)
            .children(self.find_bar(cx))
            .child(self.text_area(cx))
            .children(self.error.clone().map(error_strip))
    }
}

impl TextEditor {
    /// The keyboard and mouse handlers of the editor's column: focus, keys, and the drag.
    fn with_handlers(&self, column: Stateful<Div>, cx: &Context<Self>) -> Stateful<Div> {
        column
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .on_action(cx.listener(|view, _: &controls::RevealFocused, _, cx| {
                controls::answer(view.scroll.bounds(), cx);
            }))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::mouse_down))
            .on_mouse_move(cx.listener(Self::mouse_move))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|view, _, _, _| view.dragging = false),
            )
            // A drag that ends outside the editor ends there too.
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|view, _, _, _| view.dragging = false),
            )
    }

    /// The text, which is what a test driver clicks to type: not the bar or the strip around it.
    fn text_area(&self, cx: &mut Context<Self>) -> Div {
        div()
            .relative()
            .size_full()
            .min_h_0()
            .child(self.scroll_area(cx))
            .child(controls::measured(
                self.id.clone(),
                controls::Availability::Enabled,
                &self.controls,
            ))
    }

    fn scroll_area(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let canvas = paint::text_canvas(cx.entity())
            .h(px(self.content_height()))
            .min_h_full();
        let canvas = if self.document().is_none() {
            // A prompt wraps, so it is exactly as wide as its box.
            canvas.w_full()
        } else {
            canvas.w(px(self.content_width())).min_w_full()
        };
        div()
            .id(SharedString::from(format!("{}-scroll", self.id)))
            .size_full()
            .overflow_scroll()
            .track_scroll(&self.scroll)
            .child(canvas)
    }

    /// A file keeps room to click below its last line; a prompt is exactly its text, so a
    /// short draft never scrolls inside its box.
    fn content_height(&self) -> f32 {
        let line = theme::metric(theme::CODE_LINE);
        if self.document().is_none() {
            let rows = self.visual_rows.max(1) as f32 * line;
            return rows + 2. * theme::metric(theme::CODE_PADDING);
        }
        let rows = self.line_count() as f32 * line;
        (rows + theme::metric(FILE_ROOM_BELOW)).max(theme::metric(MIN_FILE_HEIGHT))
    }
}
