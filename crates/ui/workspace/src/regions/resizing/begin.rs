// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 10:30:00.000000
//+ Revised: 	2026/11/25 19:51:11.451899
// -----------------------------------------------------------------------------

//! Starting a drag: which regions a divider resizes, and the limits it may move within.

use super::{Divider, DividerPress, MAX_DRAWER_SHARE, RegionDrag};
use crate::regions::resolve::Span;
use orin_settings::{Arrangement, MIN_TERMINAL_HEIGHT, OpenPanels, RegionId};

impl RegionDrag {
    /// The drag a press on a divider starts. Beside the flex region it resizes the other one,
    /// taking room only from the flex region; between two others it shares their width out, so
    /// the divider follows the pointer either way.
    pub fn begin_width(
        press: DividerPress,
        spans: &[Span],
        layout: &dyn Arrangement,
        open: OpenPanels,
    ) -> Option<Self> {
        let Divider { left, right } = press.divider;
        let flex = layout.flex(open);
        if left == flex {
            return begin_beside_flex(press, (right, -1.), flex, (spans, layout));
        }
        if right == flex {
            return begin_beside_flex(press, (left, 1.), flex, (spans, layout));
        }
        begin_between(press, spans, layout)
    }

    /// Whether dragging `divider` resizes the regions beside it.
    pub fn resizes(
        divider: Divider,
        spans: &[Span],
        layout: &dyn Arrangement,
        open: OpenPanels,
    ) -> bool {
        let press = DividerPress { divider, x: 0. };
        Self::begin_width(press, spans, layout, open).is_some()
    }

    /// The drag a press at `start_y` starts on the edge of a drawer drawn `start_height` tall, in
    /// the `body_height` it shares with the regions above it.
    pub fn begin_drawer(start_y: f32, start_height: f32, body_height: f32) -> Self {
        let max = (body_height * MAX_DRAWER_SHARE).max(MIN_TERMINAL_HEIGHT);
        Self::Drawer {
            start_y,
            // It is drawn no taller than this, so the edge is here.
            start_height: start_height.min(max),
            max,
        }
    }
}

/// Resize `side`'s region, whose drag direction it names, with room taken from `flex`.
fn begin_beside_flex(
    press: DividerPress,
    side: (RegionId, f32),
    flex: RegionId,
    (spans, layout): (&[Span], &dyn Arrangement),
) -> Option<RegionDrag> {
    let (id, direction) = side;
    layout.region(id)?;
    let start_width = width_of(spans, id)?;
    let limits = layout.limits(id);
    let slack = width_of(spans, flex)? - layout.limits(flex).min;
    Some(RegionDrag::Width {
        divider: press.divider,
        id,
        start_x: press.x,
        start_width,
        direction,
        min: limits.min,
        max: (start_width + slack.max(0.)).min(limits.max),
    })
}

/// Share out the width of the two regions beside the divider, both within their limits.
fn begin_between(
    press: DividerPress,
    spans: &[Span],
    layout: &dyn Arrangement,
) -> Option<RegionDrag> {
    let Divider { left, right } = press.divider;
    layout.region(left)?;
    layout.region(right)?;
    let start_width = width_of(spans, left)?;
    let shared = start_width + width_of(spans, right)?;
    let (left, right) = (layout.limits(left), layout.limits(right));
    Some(RegionDrag::Between {
        divider: press.divider,
        start_x: press.x,
        start_width,
        shared,
        min: left.min.max(shared - right.max),
        max: left.max.min(shared - right.min),
    })
}

fn width_of(spans: &[Span], id: RegionId) -> Option<f32> {
    spans
        .iter()
        .find(|span| span.id == id)
        .map(|span| span.width)
}
