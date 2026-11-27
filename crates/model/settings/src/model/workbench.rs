// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:48.387607
//+ Revised: 	2026/11/24 07:47:58.958223
// -----------------------------------------------------------------------------

//! The Workbench layout's regions: a sidebar view, the editor groups, an agents column and a
//! terminal column, like VS Code; and its two options.

mod groups;
mod regions;
mod views;

pub use groups::{EditorGroups, SplitDirection};
pub use views::{AgentsPlacement, SidebarView};

use super::{
    arrangement::known_regions,
    region::{Region, RegionId, TerminalDock, WidthLimits},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct WorkbenchLayout {
    #[serde(deserialize_with = "known_regions")]
    pub order: Vec<RegionId>,
    /// The sidebar view's width and whether the view is shown.
    pub sidebar: Region,
    #[serde(deserialize_with = "super::lenient::known")]
    pub view: SidebarView,
    pub agents: Region,
    #[serde(deserialize_with = "super::lenient::known")]
    pub agents_as: AgentsPlacement,
    pub terminal: Region,
    #[serde(deserialize_with = "super::lenient::known")]
    pub terminal_dock: TerminalDock,
    pub groups: EditorGroups,
    /// The user just asked for a sidebar view: on a narrow window the agents step aside for it
    /// rather than the view. For this run only; Ctrl+B clears it.
    #[serde(skip)]
    pub prefer_sidebar: bool,
}

impl WorkbenchLayout {
    pub const REGIONS: [RegionId; 4] = [
        RegionId::Sidebar,
        RegionId::Editor,
        RegionId::Agents,
        RegionId::Terminal,
    ];
    const AGENTS: WidthLimits = WidthLimits {
        default: 420.0,
        min: 320.0,
        max: 1_000.0,
    };
}

impl Default for WorkbenchLayout {
    fn default() -> Self {
        Self {
            order: Self::REGIONS.to_vec(),
            sidebar: Region::default_for(RegionId::Sidebar),
            view: SidebarView::Explorer,
            agents: Region::shown(Self::AGENTS),
            agents_as: AgentsPlacement::Column,
            terminal: Region::default_for(RegionId::Terminal),
            terminal_dock: TerminalDock::Column,
            groups: EditorGroups::default(),
            prefer_sidebar: false,
        }
    }
}
