// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 10:30:00.000000
//+ Revised: 	2026/11/23 16:00:49.639562
// -----------------------------------------------------------------------------

//! Reading and writing the size a drag changes in the saved layout.

use super::RegionDrag;
use orin_settings::{Layout, RegionId};

impl RegionDrag {
    /// The size this drag changes, as `layout` has it now.
    pub(in crate::regions) fn current(&self, layout: &Layout) -> Option<f32> {
        match self {
            Self::Width { id, .. } => width_of(layout, *id),
            Self::Between { divider, .. } => width_of(layout, divider.left),
            Self::Drawer { .. } => Some(layout.terminal_height),
        }
    }

    /// Give `layout` the size this drag changes.
    pub(in crate::regions) fn apply(&self, layout: &mut Layout, size: f32) {
        match self {
            Self::Width { id, .. } => set_width(layout, *id, size),
            Self::Between {
                divider, shared, ..
            } => {
                set_width(layout, divider.left, size);
                set_width(layout, divider.right, shared - size);
            }
            Self::Drawer { .. } => layout.terminal_height = size,
        }
    }
}

fn width_of(layout: &Layout, id: RegionId) -> Option<f32> {
    layout.arrangement().region(id).map(|region| region.width)
}

fn set_width(layout: &mut Layout, id: RegionId, width: f32) {
    if let Some(region) = layout.arrangement_mut().region_mut(id) {
        region.width = width;
    }
}
