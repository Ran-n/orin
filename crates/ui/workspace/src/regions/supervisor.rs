/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 13:47:19.631831
+ Revised: 	2026/12/27 04:09:35.898012
*/

//! The Supervisor layout: agents | conversation | review | documents side by side (the documents
//! only while one is open), and the terminal in a drawer under all but the agents (or as a column
//! of its own).

use super::strategy::{LayoutStrategy, Toggle};
use crate::{
    assets::Icon, layout::NEW_AGENT_ID, sentence::Sentence, texts::title_bar as texts,
    workspace::Workspace,
};
use gpui::{AnyElement, Context};
use orin_settings::{RegionId, ReviewTab};

pub struct Supervisor;

/// Hide or show the review; Mission control has it too.
pub(super) const REVIEW_TOGGLE: Toggle = Toggle {
    region: RegionId::Review,
    control: "toggle-review",
    icon: Icon::PanelRight,
    hide: Sentence(texts::hide_review),
    show: Sentence(texts::show_review),
    action: Some("toggle_review"),
};

/// Hide or show the open documents; Mission control has it too.
pub(super) const DOCUMENTS_TOGGLE: Toggle = Toggle {
    region: RegionId::Documents,
    control: "toggle-documents",
    icon: Icon::TextFile,
    hide: Sentence(texts::hide_documents),
    show: Sentence(texts::show_documents),
    action: None,
};

impl LayoutStrategy for Supervisor {
    fn toggles(&self) -> &'static [Toggle] {
        &[
            Toggle {
                region: RegionId::Agents,
                control: "toggle-agents",
                icon: Icon::PanelLeft,
                hide: Sentence(texts::hide_agents),
                show: Sentence(texts::show_agents),
                action: Some("toggle_agents"),
            },
            REVIEW_TOGGLE,
            DOCUMENTS_TOGGLE,
        ]
    }

    fn side_region(&self) -> Option<RegionId> {
        Some(RegionId::Agents)
    }

    fn reveal_new_agent(
        &self,
        workspace: &mut Workspace,
        cx: &mut Context<Workspace>,
    ) -> &'static str {
        workspace.show_region(RegionId::Agents, cx);
        NEW_AGENT_ID
    }

    fn show_review(&self, workspace: &mut Workspace, tab: ReviewTab, cx: &mut Context<Workspace>) {
        workspace.pick_review_tab(tab, cx);
    }

    /// The agents list.
    fn show_all_agents(&self, workspace: &mut Workspace, cx: &mut Context<Workspace>) {
        workspace.show_region(RegionId::Agents, cx);
    }

    fn body(&self, workspace: &Workspace, total: f32, cx: &Context<Workspace>) -> AnyElement {
        let spans = workspace.region_spans(total, cx);
        workspace.regions_with_drawer(&spans, Some(RegionId::Agents), cx)
    }
}
