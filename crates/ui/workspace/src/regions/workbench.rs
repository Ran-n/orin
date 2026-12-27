/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 16:03:25.632933
+ Revised: 	2026/12/27 04:09:36.042116
*/

//! The Workbench layout: the sidebar view, the editor groups, an agents column and a terminal
//! column, like VS Code without its activity bar. The sidebar's … menu and Ctrl+Shift+E, G and A
//! switch its view. Regions reorder and resize as in Supervisor.

use super::strategy::{LayoutStrategy, Toggle};
use crate::{
    assets::Icon,
    layout::{NEW_AGENT_ID, NEW_AGENT_VIEW_ID},
    sentence::Sentence,
    shared::SharedAccess,
    texts::title_bar as texts,
    workspace::Workspace,
};
use gpui::{AnyElement, Context};
use orin_settings::{AgentsPlacement, RegionId, ReviewTab, SidebarView};
use std::path::PathBuf;

pub struct Workbench;

impl LayoutStrategy for Workbench {
    fn toggles(&self) -> &'static [Toggle] {
        &[
            Toggle {
                region: RegionId::Sidebar,
                control: "toggle-sidebar",
                icon: Icon::PanelLeft,
                hide: Sentence(texts::hide_sidebar),
                show: Sentence(texts::show_sidebar),
                action: Some("toggle_agents"),
            },
            Toggle {
                region: RegionId::Agents,
                control: "toggle-agents",
                icon: Icon::PanelRight,
                hide: Sentence(texts::hide_agents),
                show: Sentence(texts::show_agents),
                action: None,
            },
        ]
    }

    fn side_region(&self) -> Option<RegionId> {
        Some(RegionId::Sidebar)
    }

    /// The agents column's +, or with conversations as editor tabs the Agents view's.
    fn reveal_new_agent(
        &self,
        workspace: &mut Workspace,
        cx: &mut Context<Workspace>,
    ) -> &'static str {
        if workspace.settings(cx).layout.workbench.agents_as == AgentsPlacement::Column {
            workspace.show_region(RegionId::Agents, cx);
            return NEW_AGENT_ID;
        }
        workspace.show_view(SidebarView::Agents, cx);
        NEW_AGENT_VIEW_ID
    }

    /// Changes is Source Control; Files is the Explorer.
    fn show_review(&self, workspace: &mut Workspace, tab: ReviewTab, cx: &mut Context<Workspace>) {
        let view = match tab {
            ReviewTab::Changes => SidebarView::SourceControl,
            _ => SidebarView::Explorer,
        };
        workspace.show_view(view, cx);
    }

    /// Workbench's diffs open in the editor, as Source Control's do.
    fn review_change(&self, workspace: &mut Workspace, path: PathBuf, cx: &mut Context<Workspace>) {
        workspace.review_in_editor(&path, cx);
    }

    /// The Agents view in the sidebar.
    fn show_all_agents(&self, workspace: &mut Workspace, cx: &mut Context<Workspace>) {
        workspace.show_view(SidebarView::Agents, cx);
    }

    fn body(&self, workspace: &Workspace, total: f32, cx: &Context<Workspace>) -> AnyElement {
        let spans = workspace.region_spans(total, cx);
        workspace.regions_with_drawer(&spans, Some(RegionId::Sidebar), cx)
    }
}
