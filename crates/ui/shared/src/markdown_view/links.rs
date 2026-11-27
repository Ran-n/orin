// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:47.942634
//+ Revised: 	2026/11/24 11:25:47.942634
// -----------------------------------------------------------------------------

//! Markdown links from the keyboard: each is a tab stop, ringed while it has the keyboard, and Enter
//! or Space opens it.
//!
//! The stop has no size of its own beside the text, so the text stays one wrapped run and the mouse
//! never meets it. Doesn't own: opening a link by a click (`inline.rs`).

use super::{LinkOpener, colors::preview_colors};
use crate::controls::{
    Availability, Controls, Place, RING, RevealFocused, answer, focus_by_tab, presses, record,
};
use gpui::{
    App, BorderStyle, Bounds, FocusHandle, IntoElement, Pixels, RenderOnce, SharedString,
    TextLayout, Window, canvas, div, point, prelude::*, px, quad, rgb, transparent_black,
};
use std::ops::Range;

/// What a link does when it is opened, and where its place is noted.
#[derive(Clone)]
pub struct Links {
    pub open: LinkOpener,
    pub controls: Controls,
}

/// A link inside a text: where it is, and where it leads.
#[derive(Clone)]
pub(super) struct Link {
    pub range: Range<usize>,
    pub destination: String,
}

/// The drawn text a link is in.
#[derive(Clone)]
pub(super) struct LinkedText {
    pub text: SharedString,
    pub layout: TextLayout,
}

impl LinkedText {
    /// Where the character at `range` is drawn. `None` for one that has no width.
    fn character(&self, range: Range<usize>) -> Option<Bounds<Pixels>> {
        let start = self.layout.position_for_index(range.start)?;
        let end = self.layout.position_for_index(range.end)?;
        // Where the text wraps, a position is the end of the row above rather than the start of
        // the next.
        let left = if start.y == end.y {
            start.x
        } else {
            self.layout.bounds().left()
        };
        let corner = point(end.x, end.y + self.layout.line_height());
        (end.x > left).then(|| Bounds::from_corners(point(left, end.y), corner))
    }

    /// The box around the link's first and last characters.
    pub(super) fn around(&self, link: &Range<usize>) -> Option<Bounds<Pixels>> {
        let mut characters = self.text.get(link.clone())?.char_indices();
        let at = |(index, character): (usize, char)| {
            let start = link.start + index;
            self.character(start..start + character.len_utf8())
        };
        let first = characters.next().and_then(at)?;
        let last = characters.next_back().and_then(at).unwrap_or(first);
        Some(first.union(&last))
    }

    /// Where the link is drawn, one box per row it wraps over.
    pub(super) fn rows(&self, link: &Range<usize>) -> Vec<Bounds<Pixels>> {
        let mut rows: Vec<Bounds<Pixels>> = Vec::new();
        let text = self.text.get(link.clone()).unwrap_or_default();
        for (index, character) in text.char_indices() {
            let start = link.start + index;
            let Some(drawn) = self.character(start..start + character.len_utf8()) else {
                continue;
            };
            match rows.last_mut() {
                Some(row) if row.top() == drawn.top() => *row = row.union(&drawn),
                _ => rows.push(drawn),
            }
        }
        rows
    }
}

/// The tab stop of one link. Drawn after the text it is in, whose layout it reads.
#[derive(IntoElement)]
pub(super) struct LinkStop {
    pub id: String,
    pub link: Link,
    pub text: LinkedText,
    pub links: Links,
}

impl RenderOnce for LinkStop {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let key = SharedString::from(format!("{}-focus", self.id));
        let focus = window.use_keyed_state(key, cx, |_, cx| cx.focus_handle().tab_stop(true));
        let focus = focus.read(cx).clone();
        let place = Place::default();
        let (open, destination) = (self.links.open.clone(), self.link.destination.clone());
        let noted = place.clone();
        div()
            .id(SharedString::from(self.id.clone()))
            .absolute()
            .size_0()
            .track_focus(&focus)
            .on_action(move |_: &RevealFocused, _, cx| answer(place.get(), cx))
            .on_key_down(move |event, window, cx| {
                if presses(event) {
                    cx.stop_propagation();
                    open(&destination, window, cx);
                } else if focus_by_tab(event, window, cx) {
                    cx.stop_propagation();
                }
            })
            .child(self.marked(noted, &focus))
    }
}

impl LinkStop {
    /// Notes where the link is drawn, and draws its ring while it has the keyboard.
    fn marked(self, place: Place, focus: &FocusHandle) -> impl IntoElement {
        let Self {
            id,
            link,
            text,
            links,
        } = self;
        let (drawn, range, focus) = (text.clone(), link.range.clone(), focus.clone());
        canvas(
            move |_, window, _| {
                if let Some(bounds) = drawn.around(&range) {
                    place.set(bounds);
                    record(
                        (&id, Availability::Enabled),
                        bounds,
                        &links.controls,
                        window,
                    );
                }
            },
            move |_, (), window, _| {
                if focus.is_focused(window) {
                    paint_ring(&text.rows(&link.range), window);
                }
            },
        )
    }
}

fn paint_ring(rows: &[Bounds<Pixels>], window: &mut Window) {
    for row in rows {
        window.paint_quad(quad(
            row.dilate(px(RING)),
            px(RING),
            transparent_black(),
            px(RING),
            rgb(preview_colors().link),
            BorderStyle::Solid,
        ));
    }
}
