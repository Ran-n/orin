// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 16:03:24.962967
//+ Revised: 	2026/11/24 07:50:41.630247
// -----------------------------------------------------------------------------

//! How every tab strip's tabs look, like VS Code's editor tabs: the open one on the editor's
//! ground with an accent line on top, a dot while it has unsaved edits.

use super::press::RowPadding;
use crate::theme;
use gpui::{AnyElement, Div, ElementId, Stateful, div, prelude::*, px, rgb};
use std::path::Path;

/// The tab strip's height.
const TAB_HEIGHT: f32 = 32.0;
/// A tab is as wide as its name up to this, and past it the name is clipped.
const MAX_TAB_WIDTH: f32 = 220.0;
/// What a tab's padding and right border leave for the ring while the keyboard is on it.
pub const TAB_PADDING: RowPadding = RowPadding {
    left: 12.0,
    right: 5.0,
};
/// The same for a tab without a close button, padded alike on both sides.
pub const PLAIN_TAB_PADDING: RowPadding = RowPadding {
    left: 12.0,
    right: 13.0,
};
const ACCENT_LINE_HEIGHT: f32 = 2.0;
const DIRTY_DOT_SIZE: f32 = 7.0;
const STATUS_DOT_SIZE: f32 = 7.0;

/// Whether a tab is the strip's open one, or one behind it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabState {
    Open,
    Behind,
}

impl TabState {
    pub fn is_open(self) -> bool {
        self == Self::Open
    }
}

/// A condition such as "this is the shown agent" reads as whether its tab is open.
impl From<bool> for TabState {
    fn from(open: bool) -> Self {
        if open { Self::Open } else { Self::Behind }
    }
}

/// Whether a tab's file has edits not written to disk yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edits {
    Unsaved,
    Saved,
}

/// Whether the pointer is over a tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pointer {
    Over,
    Away,
}

pub fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Like a VS Code editor tab: the open one on the editor's ground with an accent line on top.
pub fn tab_box(id: impl Into<ElementId>, state: TabState) -> Stateful<Div> {
    theme::row()
        .id(id)
        .h(theme::scaled(TAB_HEIGHT))
        .min_w_0()
        .overflow_hidden()
        .pl_3()
        .pr_1()
        .gap_2()
        .relative()
        .bg(rgb(tab_ground(state)))
        .border_r_1()
        .border_color(rgb(theme::colors().border))
        .cursor_pointer()
        .children(state.is_open().then(accent_line))
}

/// A tab of a strip that scrolls: it keeps the width its name needs, however many there are.
pub fn strip_tab_box(id: impl Into<ElementId>, state: TabState) -> Stateful<Div> {
    tab_box(id, state)
        .flex_shrink_0()
        .max_w(theme::scaled(MAX_TAB_WIDTH))
}

/// The open tab sits on the editor's ground; the others on the panel's.
fn tab_ground(state: TabState) -> u32 {
    let colors = theme::colors();
    match state {
        TabState::Open => colors.background,
        TabState::Behind => colors.panel,
    }
}

/// The line across the top of the open tab.
fn accent_line() -> Div {
    div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(px(ACCENT_LINE_HEIGHT))
        .bg(rgb(theme::colors().accent))
}

/// The name alone fits narrow regions; the full project path is one hover away.
pub fn tab_name(name: String, state: TabState) -> Div {
    let colors = theme::colors();
    let color = match state {
        TabState::Open => colors.text,
        TabState::Behind => colors.muted,
    };
    div()
        .min_w_0()
        .overflow_hidden()
        .relative()
        .whitespace_nowrap()
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(color))
        .child(name)
}

/// An agent tab's status, in the status's colour.
pub fn status_dot(color: u32) -> Div {
    div()
        .flex_shrink_0()
        .size(theme::scaled(STATUS_DOT_SIZE))
        .rounded_full()
        .bg(rgb(color))
}

/// A tab's close button, or in its place a dot while the file has unsaved edits and the
/// pointer is elsewhere, as VS Code does.
pub fn close_or_dirty(edits: Edits, pointer: Pointer, close: AnyElement) -> AnyElement {
    match (edits, pointer) {
        (Edits::Unsaved, Pointer::Away) => dirty_dot().into_any_element(),
        _ => close,
    }
}

/// Shown while the file has unsaved changes.
pub fn dirty_dot() -> Div {
    div()
        .size(theme::scaled(DIRTY_DOT_SIZE))
        .rounded_full()
        .bg(rgb(theme::colors().walnut))
        .flex_shrink_0()
}

impl crate::workspace::Workspace {
    /// Keeps `hovered_tab` on the tab with `id` while the pointer is over it.
    pub(super) fn hover_listener(
        &self,
        id: String,
        cx: &gpui::Context<Self>,
    ) -> impl Fn(&bool, &mut gpui::Window, &mut gpui::App) + 'static {
        cx.listener(move |view, hovered: &bool, _, cx| {
            if *hovered || view.hovered_tab.as_deref() == Some(id.as_str()) {
                view.hovered_tab = hovered.then(|| id.clone());
                cx.notify();
            }
        })
    }
}
