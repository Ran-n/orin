// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 13:47:20.509684
//+ Revised: 	2026/11/24 07:51:19.940121
// -----------------------------------------------------------------------------

//! A layout places the shared components in the window. The shell asks the strategy for the
//! chosen layout once per frame, so a new layout is a new type here, not a branch elsewhere.

use super::{mission::MissionControl, supervisor::Supervisor, workbench::Workbench};
use crate::{assets::Icon, workspace::Workspace};
use gpui::{AnyElement, Context};
use orin_settings::{LayoutKind, RegionId, ReviewTab};
use std::path::PathBuf;

/// A title-bar button that hides and shows a region.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Toggle {
    pub region: RegionId,
    pub control: &'static str,
    pub icon: Icon,
    /// The action whose current key its tooltip shows, if any.
    pub action: Option<&'static str>,
}

pub trait LayoutStrategy {
    /// The title bar's region toggles, left to right.
    fn toggles(&self) -> &'static [Toggle];

    /// The region Ctrl+B hides and shows, when the layout has one.
    fn side_region(&self) -> Option<RegionId>;

    /// Bring + New agent's button on screen; the id of the button its menu opens under.
    fn reveal_new_agent(
        &self,
        workspace: &mut Workspace,
        cx: &mut Context<Workspace>,
    ) -> &'static str;

    /// Show what Changes or Files means in this layout (Ctrl+Shift+G, Ctrl+Shift+E).
    fn show_review(&self, workspace: &mut Workspace, tab: ReviewTab, cx: &mut Context<Workspace>);

    /// Show a file an agent reported changing, with its diff: in the review's Changes, for the
    /// layouts that have a review.
    fn review_change(&self, workspace: &mut Workspace, path: PathBuf, cx: &mut Context<Workspace>) {
        workspace.review_in_changes(path, cx);
    }

    /// Bring every agent into view (Ctrl+Shift+A).
    fn show_all_agents(&self, workspace: &mut Workspace, cx: &mut Context<Workspace>);

    /// Whether choosing an agent (its number key, a click, starting one) opens it in a tab.
    fn opens_agent_tabs(&self) -> bool {
        false
    }

    /// The window's body, `total` logical pixels wide, between the title bar and status bar.
    fn body(&self, workspace: &Workspace, total: f32, cx: &Context<Workspace>) -> AnyElement;
}

/// The strategy for `kind`.
pub fn strategy(kind: LayoutKind) -> &'static dyn LayoutStrategy {
    match kind {
        LayoutKind::Supervisor => &Supervisor,
        LayoutKind::Workbench => &Workbench,
        LayoutKind::MissionControl => &MissionControl,
    }
}
