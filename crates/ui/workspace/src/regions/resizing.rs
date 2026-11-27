// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 13:47:19.435269
//+ Revised: 	2026/11/25 19:51:11.283176
// -----------------------------------------------------------------------------

//! Resizing by dragging: a divider between two regions, or the terminal drawer's top edge.

mod begin;
mod layout;
mod press;

use orin_settings::{MIN_TERMINAL_HEIGHT, RegionId};

/// Smallest change worth applying and remembering.
const STEP: f32 = 0.5;
/// The drawer may take at most this share of the height it and the regions above it have.
pub(super) const MAX_DRAWER_SHARE: f32 = 0.7;

/// The line between two neighbouring regions: `left` of it and `right` of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Divider {
    pub left: RegionId,
    pub right: RegionId,
}

/// A press on a divider, `x` logical pixels from the window's left edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DividerPress {
    pub divider: Divider,
    pub x: f32,
}

/// A resize in progress and how the pointer maps to the new size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RegionDrag {
    /// One region's width, taken from the flex region beside it.
    Width {
        /// The divider dragged, the only one highlighted.
        divider: Divider,
        id: RegionId,
        start_x: f32,
        start_width: f32,
        /// +1 when the resized region is left of the divider, -1 when it is right of it.
        direction: f32,
        min: f32,
        max: f32,
    },
    Drawer {
        start_y: f32,
        start_height: f32,
        max: f32,
    },
    /// The width two neighbours share, neither of them the flex region: what one gains the other
    /// gives. The size is the left one's width.
    Between {
        divider: Divider,
        start_x: f32,
        start_width: f32,
        /// What the two take together.
        shared: f32,
        min: f32,
        max: f32,
    },
}

impl RegionDrag {
    /// Whether this drag moves `divider`.
    pub fn moves(&self, divider: Divider) -> bool {
        match self {
            Self::Width { divider: moved, .. } | Self::Between { divider: moved, .. } => {
                *moved == divider
            }
            Self::Drawer { .. } => false,
        }
    }

    /// The new size with the pointer at `(x, y)`, kept within its limits.
    pub fn size_at(&self, x: f32, y: f32) -> f32 {
        match *self {
            Self::Width {
                start_x,
                start_width,
                direction,
                min,
                max,
                ..
            } => (start_width + direction * (x - start_x)).clamp(min, max.max(min)),
            Self::Drawer {
                start_y,
                start_height,
                max,
            } => (start_height + start_y - y).clamp(MIN_TERMINAL_HEIGHT, max),
            Self::Between {
                start_x,
                start_width,
                min,
                max,
                ..
            } => (start_width + x - start_x).clamp(min, max.max(min)),
        }
    }
}
