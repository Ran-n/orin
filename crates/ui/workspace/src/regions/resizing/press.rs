// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 10:30:00.000000
//+ Revised: 	2026/11/25 19:51:11.507454
// -----------------------------------------------------------------------------

//! The pointer side of a resize: a press starts the drag, a move applies it.

use super::{DividerPress, RegionDrag, STEP};
use crate::{
    regions::{page_width, panel::frame_id, row::BODY_ID},
    shared::SharedAccess,
    workspace::Workspace,
};
use gpui::{Context, MouseDownEvent, MouseMoveEvent, Window};
use orin_settings::RegionId;

impl Workspace {
    /// A press on a divider: the start of a resize.
    pub(in crate::regions) fn press_divider(
        &mut self,
        press: DividerPress,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let spans = self.region_spans(page_width(window), cx);
        let layout = self.settings(cx).layout.arrangement();
        self.drag = RegionDrag::begin_width(press, &spans, layout, self.settings(cx).open_panels());
        cx.stop_propagation();
        cx.notify();
    }

    /// A press on the drawer's top edge: the start of a height change.
    pub(in crate::regions) fn press_drawer_edge(
        &mut self,
        event: &MouseDownEvent,
        cx: &mut Context<Self>,
    ) {
        let drawn = |id: &str| {
            let controls = self.controls.borrow();
            controls.get(id).map(|control| control.height)
        };
        // As drawn: what is above the drawer (banners, a strip of tabs) decides how tall that is.
        let (Some(height), Some(body)) = (drawn(&frame_id(RegionId::Terminal)), drawn(BODY_ID))
        else {
            return tracing::warn!(target: "orin::desktop", "the pressed drawer was not on screen");
        };
        self.drag = Some(RegionDrag::begin_drawer(
            event.position.y.into(),
            height,
            body,
        ));
        cx.stop_propagation();
        cx.notify();
    }

    pub(in crate::regions) fn resize_dragged(
        &mut self,
        event: &MouseMoveEvent,
        cx: &mut Context<Self>,
    ) {
        let Some(drag) = self.drag else { return };
        if !event.dragging() {
            self.drag = None;
            return;
        }
        let size = drag.size_at(event.position.x.into(), event.position.y.into());
        let current = drag.current(&self.settings(cx).layout).unwrap_or(size);
        if (current - size).abs() < STEP {
            return;
        }
        self.edit_settings(cx, |settings| drag.apply(&mut settings.layout, size));
        cx.notify();
    }
}
