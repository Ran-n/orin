// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 16:03:26.092426
//+ Revised: 	2026/11/26 15:30:43.475532
// -----------------------------------------------------------------------------

//! What every layout's regions have in common: an order, widths within limits, which ones are
//! shown, the region that takes the leftover width, and how they give way on a small window.
//!
//! Each layout keeps its own [`Arrangement`], so switching layouts and back restores it.

use super::{
    region::{Region, RegionId, TerminalDock, WidthLimits},
    review_pane::ReviewPane,
};
use serde::{Deserialize, Deserializer};

/// Whether the terminal is shown, in its drawer or its column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerminalState {
    Open,
    Closed,
}

/// Whether a document is open, so there is something for the documents region to show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocumentsState {
    Open,
    Closed,
}

/// What is open now in the regions that are placed only while they have something to show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpenPanels {
    pub terminal: TerminalState,
    pub documents: DocumentsState,
}

impl OpenPanels {
    pub const NONE: Self = Self {
        terminal: TerminalState::Closed,
        documents: DocumentsState::Closed,
    };
    pub const TERMINAL: Self = Self {
        terminal: TerminalState::Open,
        ..Self::NONE
    };
    pub const DOCUMENTS: Self = Self {
        documents: DocumentsState::Open,
        ..Self::NONE
    };
}

/// How a region gives way when the window is too narrow for the saved widths.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Squeeze {
    /// Narrow it, no further than its minimum.
    Shrink(RegionId),
    /// Leave it out this frame; it comes back when the window grows.
    Hide(RegionId),
}

pub trait Arrangement {
    /// The layout's regions, in their default left-to-right order.
    fn regions(&self) -> &'static [RegionId];
    fn order(&self) -> &[RegionId];
    fn order_mut(&mut self) -> &mut Vec<RegionId>;
    /// The width and visibility of a region that has them; the flex region has neither.
    fn region(&self, id: RegionId) -> Option<Region>;
    fn region_mut(&mut self, id: RegionId) -> Option<&mut Region>;
    /// The region that takes the leftover width.
    fn flex(&self, open: OpenPanels) -> RegionId;
    /// Whether `id` is placed this frame, before the window's width is considered.
    fn is_shown(&self, id: RegionId, open: OpenPanels) -> bool;
    fn terminal_dock(&self) -> TerminalDock;
    fn set_terminal_dock(&mut self, dock: TerminalDock);
    /// The order regions give way in, first to last.
    fn squeeze(&self, open: OpenPanels) -> &'static [Squeeze];

    /// The user just asked for `id`: on a window too narrow for every region, others step aside
    /// before it does. `None` (a region hidden by hand) ends that.
    fn prefer(&mut self, _id: Option<RegionId>) {}

    /// Whether the terminal takes a column: it is open and docked as one.
    fn terminal_column_shown(&self, open: OpenPanels) -> bool {
        open.terminal == TerminalState::Open && self.terminal_dock() == TerminalDock::Column
    }

    /// The review's choices, in a layout with a review region.
    fn review_pane(&self) -> Option<&ReviewPane> {
        None
    }

    fn review_pane_mut(&mut self) -> Option<&mut ReviewPane> {
        None
    }

    /// Default, narrowest and widest width of `id` in this layout.
    fn limits(&self, id: RegionId) -> WidthLimits {
        id.limits()
    }

    /// Move `id` to `index` in the order (clamped to the end).
    fn move_region(&mut self, id: RegionId, index: usize) {
        let order = self.order_mut();
        order.retain(|other| *other != id);
        let index = index.min(order.len());
        order.insert(index, id);
    }

    /// True when the order lists each of the layout's regions exactly once.
    fn order_is_complete(&self) -> bool {
        let order = self.order();
        order.len() == self.regions().len()
            && self
                .regions()
                .iter()
                .all(|id| order.iter().filter(|other| *other == id).count() == 1)
    }

    /// True when every width is within its limits and the order is complete.
    fn is_valid(&self) -> bool {
        let widths = self.regions().iter().all(|id| {
            let limits = self.limits(*id);
            self.region(*id)
                .is_none_or(|region| (limits.min..=limits.max).contains(&region.width))
        });
        widths && self.order_is_complete()
    }

    /// Put every width within its limits and repair an incomplete order; each repair is logged.
    fn normalize(&mut self) {
        if !self.order_is_complete() {
            let order = repaired_order(self.order(), self.regions());
            tracing::warn!(target: "orin::settings", saved = ?self.order(), ?order, "region order was incomplete; repaired");
            *self.order_mut() = order;
        }
        for id in self.regions() {
            let limits = self.limits(*id);
            if let Some(region) = self.region_mut(*id) {
                region.width = clamp_logged(region.width, limits, id.key());
            }
        }
    }
}

/// `saved` with the regions it misses put after the ones they follow by default, so a file from
/// before a region existed keeps its order. Repeated or foreign regions mean a damaged file, which
/// gets the default order.
fn repaired_order(saved: &[RegionId], regions: &[RegionId]) -> Vec<RegionId> {
    let damaged = saved
        .iter()
        .enumerate()
        .any(|(index, id)| !regions.contains(id) || saved[..index].contains(id));
    if damaged {
        return regions.to_vec();
    }
    let mut order = saved.to_vec();
    for (index, id) in regions.iter().enumerate() {
        if !order.contains(id) {
            order.insert(place_after(&order, regions[..index].last()), *id);
        }
    }
    order
}

/// Where a region goes in `order`: after `previous`, or first without one.
fn place_after(order: &[RegionId], previous: Option<&RegionId>) -> usize {
    order
        .iter()
        .position(|id| Some(id) == previous)
        .map_or(0, |position| position + 1)
}

/// `value` within `limits`; a value that isn't a number becomes the default.
pub(super) fn clamp_logged(value: f32, limits: WidthLimits, what: &str) -> f32 {
    let fixed = if value.is_finite() {
        value.clamp(limits.min, limits.max)
    } else {
        limits.default
    };
    if fixed != value {
        tracing::warn!(target: "orin::settings", what, value, fixed, "layout size out of range; clamped");
    }
    fixed
}

/// The regions in a saved order, skipping (with a warning) names this version doesn't know.
pub(super) fn known_regions<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<RegionId>, D::Error> {
    let names = Vec::<serde_json::Value>::deserialize(deserializer)?;
    Ok(names
        .into_iter()
        .filter_map(|name| {
            let region = serde_json::from_value(name.clone()).ok();
            if region.is_none() {
                super::lenient::unknown(&name);
            }
            region
        })
        .collect())
}
