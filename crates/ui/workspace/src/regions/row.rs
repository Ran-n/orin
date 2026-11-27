// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:00:45.824426
//+ Revised: 	2026/11/27 01:16:28.169935
// -----------------------------------------------------------------------------

//! The regions as every layout draws them: side by side with dividers between them, and the
//! terminal drawer under all but a side region, which keeps its full height.

use super::{
    panel::PanelWidth,
    resizing::{Divider, RegionDrag},
    resolve::Span,
};
use crate::{
    controls::{Availability, measured},
    shared::SharedAccess,
    theme,
    workspace::Workspace,
};
use gpui::{AnyElement, Context, Div, div, prelude::*};
use orin_settings::{RegionId, TerminalDock};

/// The id the drawer and the regions above it are measured under, together.
pub(super) const BODY_ID: &str = "drawer-body";

/// A row with an end region at full height: every shown region, the end one's index,
/// and the others, which sit above the drawer.
struct FullHeight<'a> {
    spans: &'a [Span],
    index: usize,
    rest: Vec<Span>,
}

/// The shown regions other than `id`, in their order.
fn without(spans: &[Span], id: RegionId) -> Vec<Span> {
    spans.iter().copied().filter(|span| span.id != id).collect()
}

impl Workspace {
    /// The regions, with the terminal drawer under all but `side`; `side` at either end keeps
    /// its full height. Without a `side` the drawer spans every region.
    pub(super) fn regions_with_drawer(
        &self,
        spans: &[Span],
        side: Option<RegionId>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let layout = &self.settings(cx).layout;
        let drawer =
            layout.terminal_open && layout.arrangement().terminal_dock() == TerminalDock::Bottom;
        if !drawer {
            return self.regions_row(spans, cx).into_any_element();
        }
        let side_at = side.and_then(|side| spans.iter().position(|span| span.id == side));
        let last = spans.len().saturating_sub(1);
        match side_at {
            Some(index) if index == 0 || index == last => self.with_full_height(spans, index, cx),
            _ => self.above_drawer(spans, cx),
        }
        .into_any_element()
    }

    /// The shown regions left to right with dividers between them; the flex region fills.
    pub(super) fn regions_row(&self, spans: &[Span], cx: &Context<Self>) -> Div {
        let flex = self.flex_region(cx);
        let mut row = div().flex().flex_1().min_h_0().w_full();
        for (index, span) in spans.iter().enumerate() {
            if let Some(previous) = index.checked_sub(1).map(|index| spans[index]) {
                let divider = Divider {
                    left: previous.id,
                    right: span.id,
                };
                row = row.child(self.divider(divider, self.resizable(divider, spans, cx), cx));
            }
            let width = if span.id == flex {
                PanelWidth::Fill
            } else {
                PanelWidth::Span
            };
            row = row.child(self.region_panel(*span, width, cx));
        }
        row
    }

    /// Regions above, the drawer below, across the whole width.
    fn above_drawer(&self, spans: &[Span], cx: &Context<Self>) -> Div {
        theme::column()
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .child(self.regions_row(spans, cx))
            .child(self.drawer(cx))
            .child(measured(BODY_ID, Availability::Enabled, &self.controls))
    }

    /// The region at `index` (an end) at full height; the rest above the drawer on the other side.
    fn with_full_height(&self, spans: &[Span], index: usize, cx: &Context<Self>) -> Div {
        let agents = spans[index];
        let row = FullHeight {
            spans,
            index,
            rest: without(spans, agents.id),
        };
        let divider = self.full_height_divider(&row, cx);
        let side = self.region_panel(agents, PanelWidth::Span, cx);
        let main = self.above_drawer(&row.rest, cx).into_any_element();
        let [first, second] = if index == 0 {
            [side, main]
        } else {
            [main, side]
        };
        div()
            .flex()
            .flex_1()
            .min_h_0()
            .w_full()
            .child(first)
            .children(divider)
            .child(second)
    }

    /// The divider between the full-height region and its neighbour among the rest, if any.
    fn full_height_divider(&self, row: &FullHeight, cx: &Context<Self>) -> Option<AnyElement> {
        let agents = row.spans[row.index];
        let neighbour = if row.index == 0 {
            row.rest.first()
        } else {
            row.rest.last()
        }?;
        let divider = divider_ends(row.index, agents.id, neighbour.id);
        Some(self.divider(divider, self.resizable(divider, row.spans, cx), cx))
    }

    /// The region that takes the width the others leave.
    fn flex_region(&self, cx: &Context<Self>) -> RegionId {
        let layout = &self.settings(cx).layout;
        layout.arrangement().flex(self.settings(cx).open_panels())
    }

    /// A divider can be dragged when one of the regions beside it has a width of its own, and
    /// not while Orin closes, as the grips and the drawer's edge can't.
    fn resizable(&self, divider: Divider, spans: &[Span], cx: &Context<Self>) -> Availability {
        if self.closing(cx) {
            return Availability::Disabled;
        }
        let layout = self.settings(cx).layout.arrangement();
        Availability::from(RegionDrag::resizes(
            divider,
            spans,
            layout,
            self.settings(cx).open_panels(),
        ))
    }
}

/// The regions either side of a divider: `agents` comes first when it is the first region.
fn divider_ends(index: usize, agents: RegionId, neighbour: RegionId) -> Divider {
    if index == 0 {
        Divider {
            left: agents,
            right: neighbour,
        }
    } else {
        Divider {
            left: neighbour,
            right: agents,
        }
    }
}
