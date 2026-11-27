// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 16:03:24.872768
//+ Revised: 	2026/11/24 07:50:41.040552
// -----------------------------------------------------------------------------

//! Workbench's sidebar view: the Explorer, Source Control (every changed file in the project,
//! as Staged and Changes), or the agents grouped by what they need.

mod source_control;

use super::{header_title, regions::NEW_AGENT_VIEW_ID};
use crate::{regions::RegionParts, shared::SharedAccess, workspace::Workspace};
use gpui::{Context, div, prelude::*};
use orin_settings::SidebarView;

impl Workspace {
    /// Show `view` in the sidebar, whatever was shown.
    pub fn show_view(&mut self, view: SidebarView, cx: &mut Context<Self>) {
        self.asked_region = None;
        self.edit_settings(cx, |settings| {
            settings.layout.workbench.view = view;
            settings.layout.workbench.sidebar.visible = true;
            settings.layout.workbench.prefer_sidebar = true;
        });
        self.changed(cx);
    }

    pub(super) fn sidebar_parts(&self, cx: &Context<Self>) -> RegionParts {
        match self.settings(cx).layout.workbench.view {
            SidebarView::Explorer => RegionParts {
                header: vec![
                    header_title("Explorer"),
                    div().flex_1().into_any_element(),
                    self.refresh_button(cx),
                ],
                body: self.explorer_pane(cx),
                panel_ground: true,
            },
            SidebarView::SourceControl => RegionParts {
                header: vec![header_title("Source control")],
                body: self.source_control(cx),
                panel_ground: true,
            },
            SidebarView::Agents => self.agents_parts(NEW_AGENT_VIEW_ID, cx),
        }
    }
}
