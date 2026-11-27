// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 13:47:19.501505
//+ Revised: 	2026/11/24 07:51:19.419818
// -----------------------------------------------------------------------------

//! Fit the chosen layout's remembered widths into the window.
//!
//! The flex region takes whatever the others leave. When the window is too narrow for the saved
//! widths, regions give way in the layout's squeeze order: some narrow (no further than their
//! minimum), some step aside until the window grows again and leave their room to the others.

use orin_settings::{Arrangement, OpenPanels, RegionId, Squeeze};

/// One shown region this frame: where its left edge is and how wide it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub id: RegionId,
    pub left: f32,
    pub width: f32,
}

impl Span {
    pub fn right(&self) -> f32 {
        self.left + self.width
    }
}

/// The shown regions and the width each asks for; the flex region asks for none.
type Widths = Vec<(RegionId, Option<f32>)>;

/// The window's width, the line between regions, and the layout fitted into them.
pub struct Room<'a> {
    pub layout: &'a dyn Arrangement,
    pub open: OpenPanels,
    /// The region just asked for, which is the last to step aside.
    pub asked: Option<RegionId>,
    pub total: f32,
    pub divider: f32,
}

/// The shown regions as they fit when none was just asked for.
#[cfg(test)]
pub fn resolve(layout: &dyn Arrangement, open: OpenPanels, total: f32, divider: f32) -> Vec<Span> {
    let room = Room {
        layout,
        open,
        asked: None,
        total,
        divider,
    };
    room.spans()
}

impl Room<'_> {
    /// The shown regions left to right, `divider` logical pixels apart, in `total` pixels.
    pub fn spans(&self) -> Vec<Span> {
        self.place(&self.fitted())
    }

    /// The order the regions give way in: the layout's, except that the region just asked for
    /// steps aside only once nothing else can.
    fn squeezes(&self) -> Vec<Squeeze> {
        let order = self.layout.squeeze(self.open);
        let asked_hides = |squeeze: &Squeeze| match (squeeze, self.asked) {
            (Squeeze::Hide(id), Some(asked)) => *id == asked,
            _ => false,
        };
        let (last, mut squeezes): (Vec<Squeeze>, Vec<Squeeze>) =
            order.iter().copied().partition(asked_hides);
        squeezes.extend(last);
        squeezes
    }

    /// Each shown region's width once enough of them have given way.
    fn fitted(&self) -> Widths {
        let squeezes = self.squeezes();
        let mut asked = self.shown_widths();
        let mut widths = asked.clone();
        for (index, squeeze) in squeezes.iter().enumerate() {
            if self.overflow(&widths) <= 0. {
                break;
            }
            match *squeeze {
                Squeeze::Shrink(id) => self.shrink(&mut widths, id),
                Squeeze::Hide(id) if id == self.flex() => {}
                // The others start again from what they asked for, in the room it leaves.
                Squeeze::Hide(id) => {
                    asked.retain(|(shown, _)| *shown != id);
                    widths.clone_from(&asked);
                    self.shrink_each(&mut widths, &squeezes[..index]);
                }
            }
        }
        widths
    }

    fn flex(&self) -> RegionId {
        self.layout.flex(self.open)
    }

    /// Each shown region with the width it asks for; the flex region takes the rest.
    fn shown_widths(&self) -> Widths {
        let flex = self.flex();
        self.layout
            .order()
            .iter()
            .filter(|id| self.layout.is_shown(**id, self.open))
            .map(|id| {
                let width = self
                    .layout
                    .region(*id)
                    .filter(|_| *id != flex)
                    .map(|region| region.width);
                (*id, width)
            })
            .collect()
    }

    /// What the dividers between the shown regions take.
    fn dividers(&self, widths: &Widths) -> f32 {
        self.divider * widths.len().saturating_sub(1) as f32
    }

    /// How many pixels the shown regions, with their dividers, overflow the window by.
    fn overflow(&self, widths: &Widths) -> f32 {
        let fixed: f32 = widths.iter().filter_map(|(_, width)| *width).sum();
        fixed + self.dividers(widths) + self.layout.limits(self.flex()).min - self.total
    }

    /// Narrow `id` towards its minimum, by no more than the overflow.
    fn shrink(&self, widths: &mut Widths, id: RegionId) {
        let excess = self.overflow(widths).max(0.);
        let min = self.layout.limits(id).min;
        if let Some((_, Some(width))) = widths.iter_mut().find(|(shown, _)| *shown == id) {
            *width -= (*width - min).clamp(0., excess);
        }
    }

    /// Narrow again every region that had narrowed before another stepped aside.
    fn shrink_each(&self, widths: &mut Widths, squeezes: &[Squeeze]) {
        for squeeze in squeezes {
            if let Squeeze::Shrink(id) = *squeeze {
                self.shrink(widths, id);
            }
        }
    }

    /// Lay the regions out left to right; the one without a width takes the rest.
    fn place(&self, widths: &Widths) -> Vec<Span> {
        let fixed: f32 = widths.iter().filter_map(|(_, width)| *width).sum();
        let rest = (self.total - self.dividers(widths) - fixed).max(0.);
        let mut left = 0.;
        widths
            .iter()
            .map(|(id, width)| {
                let span = Span {
                    id: *id,
                    left,
                    width: width.unwrap_or(rest),
                };
                left += span.width + self.divider;
                span
            })
            .collect()
    }
}
