// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 13:47:19.157834
//+ Revised: 	2026/11/25 19:51:11.174113
// -----------------------------------------------------------------------------

//! The terminal drawer: under the conversation and review, resized by its top edge.

use super::{panel::region_body, resizing::MAX_DRAWER_SHARE};
use crate::{shared::SharedAccess, theme, workspace::Workspace};
use gpui::{AnyElement, Context, prelude::*, px, relative, rgb};
use orin_settings::RegionId;

impl Workspace {
    pub(super) fn drawer(&self, cx: &Context<Self>) -> AnyElement {
        // The terminal draws to whatever width it is given.
        let parts = self.region_parts(RegionId::Terminal, 0., cx);
        let height = self.settings(cx).layout.terminal_height;
        theme::column()
            .id("terminal-drawer")
            .relative()
            .w_full()
            .h(px(height))
            // A window made shorter since the height was chosen still keeps room above.
            .max_h(relative(MAX_DRAWER_SHARE))
            .flex_shrink_0()
            .bg(rgb(theme::colors().background))
            .child(self.drawer_edge(cx))
            .child(self.region_header(RegionId::Terminal, parts.header, cx))
            .child(region_body(parts.body))
            .child(self.region_frame(RegionId::Terminal))
            .into_any_element()
    }
}
