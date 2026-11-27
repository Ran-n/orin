// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 17:28:12.548168
//+ Revised: 	2026/11/23 16:00:49.841722
// -----------------------------------------------------------------------------

//! The Mission control layout: a tab strip with All agents (a grid of live tiles) and a tab per
//! opened agent (its conversation and review, as in Supervisor). The terminal drawer spans the
//! whole body; there is no agents list, so Ctrl+B and the agents toggle have nothing to do.

use super::{
    strategy::{LayoutStrategy, Toggle},
    supervisor::{DOCUMENTS_TOGGLE, REVIEW_TOGGLE},
};
use crate::{layout::MISSION_NEW_AGENT_ID, theme, workspace::Workspace};
use gpui::{AnyElement, Context, prelude::*};
use orin_settings::{RegionId, ReviewTab};

pub struct MissionControl;

impl LayoutStrategy for MissionControl {
    fn toggles(&self) -> &'static [Toggle] {
        &[REVIEW_TOGGLE, DOCUMENTS_TOGGLE]
    }

    fn side_region(&self) -> Option<RegionId> {
        None
    }

    /// + New agent is always in the tab strip.
    fn reveal_new_agent(&self, _: &mut Workspace, _: &mut Context<Workspace>) -> &'static str {
        MISSION_NEW_AGENT_ID
    }

    /// Files or Changes beside the grid, or beside the agent's conversation in its tab.
    fn show_review(&self, workspace: &mut Workspace, tab: ReviewTab, cx: &mut Context<Workspace>) {
        workspace.pick_review_tab(tab, cx);
    }

    /// The All agents tab.
    fn show_all_agents(&self, workspace: &mut Workspace, cx: &mut Context<Workspace>) {
        workspace.show_all_agents(cx);
    }

    fn opens_agent_tabs(&self) -> bool {
        true
    }

    fn body(&self, workspace: &Workspace, total: f32, cx: &Context<Workspace>) -> AnyElement {
        let spans = workspace.region_spans(total, cx);
        theme::column()
            .flex_1()
            .min_h_0()
            .w_full()
            .child(workspace.mission_tab_strip(cx))
            .child(workspace.regions_with_drawer(&spans, None, cx))
            .into_any_element()
    }
}
