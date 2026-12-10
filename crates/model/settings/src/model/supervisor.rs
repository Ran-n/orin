/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 16:03:26.386240
+ Revised: 	2026/12/10 00:25:14.247805
*/

//! The Supervisor layout's regions: agents | conversation | review | documents, with the terminal
//! as a column of its own at the right (the default) or in a drawer.

use super::{
    arrangement::{Arrangement, DocumentsState, OpenPanels, Squeeze, known_regions},
    region::{Region, RegionId, TerminalDock},
    review_pane::ReviewPane,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct SupervisorLayout {
    /// Left-to-right order; every region exactly once (the terminal counts only as a column).
    /// Names Orin doesn't know are dropped on load, so normalizing restores the default.
    #[serde(deserialize_with = "known_regions")]
    pub order: Vec<RegionId>,
    pub agents: Region,
    /// The review and documents; saved flat (`review`, `review_wide`, `review_tab`) as before they
    /// had a type.
    #[serde(flatten)]
    pub pane: ReviewPane,
    #[serde(deserialize_with = "super::lenient::known")]
    pub terminal_dock: TerminalDock,
    /// The terminal's width when it is docked as a column.
    pub terminal_column: Region,
    /// The user just asked for the agents: on a narrow window the documents step aside for them
    /// rather than the agents. For this run only; asking for the documents clears it.
    #[serde(skip)]
    pub prefer_agents: bool,
}

/// With no document shown, every region only narrows.
const SHRINK_ALL: [Squeeze; 3] = [
    Squeeze::Shrink(RegionId::Review),
    Squeeze::Shrink(RegionId::Terminal),
    Squeeze::Shrink(RegionId::Agents),
];
const SHRINK_THEN_HIDE_AGENTS: [Squeeze; 5] = shrink_then_hide(RegionId::Agents);
const SHRINK_THEN_HIDE_DOCUMENTS: [Squeeze; 5] = shrink_then_hide(RegionId::Documents);

/// Every region narrows, then `hidden` steps aside.
const fn shrink_then_hide(hidden: RegionId) -> [Squeeze; 5] {
    [
        Squeeze::Shrink(RegionId::Review),
        Squeeze::Shrink(RegionId::Documents),
        Squeeze::Shrink(RegionId::Terminal),
        Squeeze::Shrink(RegionId::Agents),
        Squeeze::Hide(hidden),
    ]
}

impl SupervisorLayout {
    pub const REGIONS: [RegionId; 5] = [
        RegionId::Agents,
        RegionId::Conversation,
        RegionId::Review,
        RegionId::Documents,
        RegionId::Terminal,
    ];
    /// The terminal column's first width, as wide as VS Code's narrow panels.
    const TERMINAL_COLUMN: f32 = 320.0;
}

impl Default for SupervisorLayout {
    fn default() -> Self {
        Self {
            order: Self::REGIONS.to_vec(),
            agents: Region::default_for(RegionId::Agents),
            pane: ReviewPane::default(),
            // The owner's "terminal on the far right" (2026-11-17); a saved dock is kept.
            terminal_dock: TerminalDock::Column,
            terminal_column: Region {
                width: Self::TERMINAL_COLUMN,
                visible: true,
            },
            prefer_agents: false,
        }
    }
}

impl Arrangement for SupervisorLayout {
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
            RegionId::Agents => Some(self.agents),
            RegionId::Terminal => Some(self.terminal_column),
            _ => self.pane.region(id),
        }
    }

    fn region_mut(&mut self, id: RegionId) -> Option<&mut Region> {
        match id {
            RegionId::Agents => Some(&mut self.agents),
            RegionId::Terminal => Some(&mut self.terminal_column),
            _ => self.pane.region_mut(id),
        }
    }

    /// The conversation, or the documents or review in wide review.
    fn flex(&self, open: OpenPanels) -> RegionId {
        if self.pane.review_wide {
            self.pane.wide_region(open)
        } else {
            RegionId::Conversation
        }
    }

    /// Hidden regions, the documents while none is open, a terminal in the drawer, and the
    /// conversation during wide review are not.
    fn is_shown(&self, id: RegionId, open: OpenPanels) -> bool {
        match id {
            RegionId::Agents => self.agents.visible,
            RegionId::Conversation => !self.pane.review_wide,
            RegionId::Review => self.pane.review_shown(open),
            RegionId::Documents => self.pane.documents_shown(open),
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

    /// The review shrinks first, then the documents, the terminal column and the agents. Where
    /// even that isn't enough for a document beside its listing, the agents step aside, or the
    /// documents right after the user asked for the agents.
    fn squeeze(&self, open: OpenPanels) -> &'static [Squeeze] {
        match (open.documents, self.prefer_agents) {
            (DocumentsState::Closed, _) => &SHRINK_ALL,
            (DocumentsState::Open, _) if !self.pane.documents.visible => &SHRINK_ALL,
            (DocumentsState::Open, false) => &SHRINK_THEN_HIDE_AGENTS,
            (DocumentsState::Open, true) => &SHRINK_THEN_HIDE_DOCUMENTS,
        }
    }

    fn prefer(&mut self, id: Option<RegionId>) {
        match id {
            Some(RegionId::Agents) => self.prefer_agents = true,
            Some(RegionId::Documents) | None => self.prefer_agents = false,
            Some(_) => {}
        }
    }

    fn review_pane(&self) -> Option<&ReviewPane> {
        Some(&self.pane)
    }

    fn review_pane_mut(&mut self) -> Option<&mut ReviewPane> {
        Some(&mut self.pane)
    }
}

#[cfg(test)]
mod tests {
    use super::{RegionId, SHRINK_THEN_HIDE_AGENTS, Squeeze, shrink_then_hide};

    /// The orders are built at compile time; run here, so a change to them is seen.
    #[test]
    fn unit_every_region_narrows_before_the_given_one_steps_aside() {
        let order = shrink_then_hide(RegionId::Documents);
        assert_eq!(order[..4], SHRINK_THEN_HIDE_AGENTS[..4]);
        assert_eq!(order[4], Squeeze::Hide(RegionId::Documents));
        assert_eq!(SHRINK_THEN_HIDE_AGENTS[4], Squeeze::Hide(RegionId::Agents));
        assert!(
            order[..4]
                .iter()
                .all(|squeeze| matches!(squeeze, Squeeze::Shrink(_)))
        );
    }
}
