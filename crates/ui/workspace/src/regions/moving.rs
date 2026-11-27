// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 13:47:19.300297
//+ Revised: 	2026/11/23 16:00:49.914671
// -----------------------------------------------------------------------------

//! Moving a region to another place in the row: by dragging its header, or one step at a time
//! from its menu. Every layout's regions move this way.

use super::resolve::Span;
use crate::{shared::SharedAccess, workspace::Workspace};
use gpui::{Context, MouseMoveEvent, Window};
use orin_settings::RegionId;

/// Pointer travel before pressing a header turns into moving the region.
pub const MOVE_THRESHOLD: f32 = 4.0;

/// A press on region `id`'s header, `x` logical pixels from the window's left edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeaderPress {
    pub id: RegionId,
    pub x: f32,
}

/// A region being moved by its header: where it started and where the pointer is now.
#[derive(Clone, Debug, PartialEq)]
pub struct RegionMove {
    pub id: RegionId,
    start_x: f32,
    x: f32,
    /// The shown regions when the move began, left to right.
    shown: Vec<RegionId>,
    /// Centres of the other shown regions, left to right.
    centres: Vec<f32>,
}

impl RegionMove {
    pub fn begin(id: RegionId, spans: &[Span], x: f32) -> Self {
        Self {
            id,
            start_x: x,
            x,
            shown: spans.iter().map(|span| span.id).collect(),
            centres: spans
                .iter()
                .filter(|span| span.id != id)
                .map(|span| (span.left + span.right()) / 2.)
                .collect(),
        }
    }

    pub fn track(&mut self, x: f32) {
        self.x = x;
    }

    /// True once the pointer has travelled far enough to count as a move rather than a click.
    pub fn started(&self) -> bool {
        (self.x - self.start_x).abs() >= MOVE_THRESHOLD
    }

    /// Where the region lands among the shown ones: after every centre the pointer has passed.
    pub fn target(&self) -> usize {
        self.centres
            .iter()
            .filter(|centre| **centre < self.x)
            .count()
    }

    /// `order` with this move applied; hidden regions keep their places among the shown ones.
    pub fn apply(&self, order: &[RegionId]) -> Vec<RegionId> {
        if !self.started() {
            return order.to_vec();
        }
        let mut shown: Vec<RegionId> = self
            .shown
            .iter()
            .copied()
            .filter(|id| *id != self.id)
            .collect();
        shown.insert(self.target().min(shown.len()), self.id);
        let mut moved = shown.into_iter();
        order
            .iter()
            .map(|id| match self.shown.contains(id) {
                true => moved.next().unwrap_or(*id),
                false => *id,
            })
            .collect()
    }
}

/// `order` with `id` moved to the far side of the shown region `step` places away (-1 left, +1
/// right). Every other region keeps its place, hidden ones included.
pub fn step_order(
    order: &[RegionId],
    shown: &[RegionId],
    id: RegionId,
    step: isize,
) -> Vec<RegionId> {
    let Some(neighbour) = shown_neighbour(shown, id, step) else {
        return order.to_vec();
    };
    let mut result: Vec<RegionId> = order.iter().copied().filter(|other| *other != id).collect();
    if let Some(index) = result.iter().position(|other| other == neighbour) {
        result.insert(index + usize::from(step > 0), id);
    }
    result
}

/// The shown region `step` places away from `id`, if there is one.
fn shown_neighbour(shown: &[RegionId], id: RegionId, step: isize) -> Option<&RegionId> {
    let position = shown.iter().position(|other| *other == id)?;
    shown.get(position.checked_add_signed(step)?)
}

impl Workspace {
    /// A press on a region's header: the start of a move if the pointer then travels.
    pub(super) fn press_header(
        &mut self,
        press: HeaderPress,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let spans = self.region_spans(super::page_width(window), cx);
        self.moving = Some(RegionMove::begin(press.id, &spans, press.x));
        cx.stop_propagation();
    }

    /// Follow the pointer, redrawing only when the region would land somewhere else.
    pub(super) fn track_move(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some(moving) = &mut self.moving else {
            return;
        };
        if !event.dragging() {
            self.moving = None;
            cx.notify();
            return;
        }
        let before = (moving.started(), moving.target());
        moving.track(event.position.x.into());
        if (moving.started(), moving.target()) != before {
            cx.notify();
        }
    }

    pub(super) fn end_move(&mut self, cx: &mut Context<Self>) {
        let Some(moving) = self.moving.take() else {
            return;
        };
        let order = moving.apply(self.settings(cx).layout.arrangement().order());
        self.set_order(order, cx);
    }

    /// Save a new region order, if it differs.
    pub(super) fn set_order(&mut self, order: Vec<RegionId>, cx: &mut Context<Self>) {
        if order == self.settings(cx).layout.arrangement().order() {
            cx.notify();
            return;
        }
        self.edit_settings(cx, |settings| {
            *settings.layout.arrangement_mut().order_mut() = order
        });
        self.changed(cx);
    }
}
