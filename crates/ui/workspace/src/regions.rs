// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 13:47:19.227548
//+ Revised: 	2026/11/27 01:40:53.713300
// -----------------------------------------------------------------------------

//! The window's regions: where each component sits, how wide it is, and how the user resizes,
//! hides and reorders them.
//!
//! A [`LayoutStrategy`] places the components; the Supervisor layout (agents | conversation |
//! review | documents, with the terminal in a drawer) is the first. Moving, resizing and the terminal dock
//! are shared, so every layout gets them.

mod divider;
mod drawer;
mod mission;
mod moving;
mod panel;
mod resizing;
#[cfg(test)]
mod resizing_tests;
mod resolve;
#[cfg(test)]
mod resolve_tests;
mod row;
mod strategy;
mod supervisor;
#[cfg(test)]
mod tests;
mod toggles;
mod workbench;
#[cfg(test)]
mod workbench_tests;

pub use moving::RegionMove;
pub use panel::RegionParts;
pub use resizing::RegionDrag;
pub use strategy::{Toggle, strategy};
pub use toggles::Step;

use super::{shared::SharedAccess, theme, workspace::Workspace};
use gpui::{App, Context, MouseMoveEvent, Window};
use orin_settings::{Layout, RegionId, TerminalDock};
use resolve::{Room, Span};

pub use crate::widgets::page_width;

/// The key context of everything in the terminal, so a shortcut can be left to the shell.
pub const TERMINAL_CONTEXT: &str = "Terminal";

impl Workspace {
    /// The layout as drawn this frame: a region being moved is shown at its prospective place.
    pub fn shown_layout(&self, cx: &App) -> Layout {
        let mut layout = self.settings(cx).layout.clone();
        if let Some(moving) = &self.moving {
            let order = moving.apply(layout.arrangement().order());
            *layout.arrangement_mut().order_mut() = order;
        }
        layout
    }

    /// The shown regions, left to right, in a window `total` logical pixels wide.
    pub fn region_spans(&self, total: f32, cx: &App) -> Vec<Span> {
        let layout = self.shown_layout(cx);
        let room = Room {
            layout: layout.arrangement(),
            open: self.settings(cx).open_panels(),
            asked: self.asked_region,
            total,
            divider: theme::metric(theme::DIVIDER_WIDTH),
        };
        room.spans()
    }

    /// Whether `id` is drawn in this window: shown, and not set aside for want of room.
    pub fn region_drawn(&self, id: RegionId, window: &Window, cx: &App) -> bool {
        self.region_spans(page_width(window), cx)
            .iter()
            .any(|span| span.id == id)
    }

    /// Follow the pointer for whichever is in progress: a region move or a resize.
    pub fn follow_pointer(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        if self.moving.is_some() {
            self.track_move(event, cx);
        } else {
            self.resize_dragged(event, cx);
        }
    }

    /// Whether the terminal is on screen: open, and not set aside for want of room.
    pub fn terminal_drawn(&self, window: &Window, cx: &App) -> bool {
        let layout = &self.settings(cx).layout;
        let drawer = layout.arrangement().terminal_dock() == TerminalDock::Bottom;
        layout.terminal_open && (drawer || self.region_drawn(RegionId::Terminal, window, cx))
    }

    /// Drop a move or resize without finishing it, as when Orin quits under it: the release that
    /// would end it is no longer heard.
    pub fn drop_pointer_drag(&mut self) {
        self.moving = None;
        self.drag = None;
    }

    /// Finish a move or resize when the button is released.
    pub fn end_pointer_drag(&mut self, cx: &mut Context<Self>) {
        self.end_move(cx);
        if self.drag.take().is_some() {
            cx.notify();
        }
    }
}
