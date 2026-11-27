// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 13:03:16.943485
//+ Revised: 	2026/11/23 16:00:47.302556
// -----------------------------------------------------------------------------

//! How the Workbench's regions arrange: which are shown, their widths, and what gives way first
//! when the window is narrow.

use super::{AgentsPlacement, WorkbenchLayout};
use crate::model::{
    arrangement::{Arrangement, OpenPanels, Squeeze},
    region::{Region, RegionId, TerminalDock, WidthLimits},
};

impl Arrangement for WorkbenchLayout {
    fn regions(&self) -> &'static [RegionId] {
        &Self::REGIONS
    }

    fn order(&self) -> &[RegionId] {
        &self.order
    }

    fn order_mut(&mut self) -> &mut Vec<RegionId> {
        &mut self.order
    }

    fn region(&self, id: RegionId) -> Option<Region> {
        match id {
            RegionId::Sidebar => Some(self.sidebar),
            RegionId::Agents => Some(self.agents),
            RegionId::Terminal => Some(self.terminal),
            _ => None,
        }
    }

    fn region_mut(&mut self, id: RegionId) -> Option<&mut Region> {
        match id {
            RegionId::Sidebar => Some(&mut self.sidebar),
            RegionId::Agents => Some(&mut self.agents),
            RegionId::Terminal => Some(&mut self.terminal),
            _ => None,
        }
    }

    fn flex(&self, _open: OpenPanels) -> RegionId {
        RegionId::Editor
    }

    /// The agents column is gone while conversations are editor tabs.
    fn is_shown(&self, id: RegionId, open: OpenPanels) -> bool {
        match id {
            RegionId::Sidebar => self.sidebar.visible,
            RegionId::Editor => true,
            RegionId::Agents => self.agents.visible && self.agents_as == AgentsPlacement::Column,
            RegionId::Terminal => self.terminal_column_shown(open),
            _ => false,
        }
    }

    fn terminal_dock(&self) -> TerminalDock {
        self.terminal_dock
    }

    fn set_terminal_dock(&mut self, dock: TerminalDock) {
        self.terminal_dock = dock;
    }

    /// The terminal column hides first, then the sidebar view; then the agents narrow. Right
    /// after the user asked for a sidebar view, the agents step aside before it does.
    fn squeeze(&self, _open: OpenPanels) -> &'static [Squeeze] {
        if self.prefer_sidebar {
            &[
                Squeeze::Hide(RegionId::Terminal),
                Squeeze::Hide(RegionId::Agents),
                Squeeze::Hide(RegionId::Sidebar),
            ]
        } else {
            &[
                Squeeze::Hide(RegionId::Terminal),
                Squeeze::Hide(RegionId::Sidebar),
                Squeeze::Shrink(RegionId::Agents),
            ]
        }
    }

    fn prefer(&mut self, id: Option<RegionId>) {
        match id {
            Some(RegionId::Sidebar) => self.prefer_sidebar = true,
            Some(RegionId::Agents) | None => self.prefer_sidebar = false,
            Some(_) => {}
        }
    }

    fn limits(&self, id: RegionId) -> WidthLimits {
        match id {
            RegionId::Agents => Self::AGENTS,
            _ => id.limits(),
        }
    }
}
