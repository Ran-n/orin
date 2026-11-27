// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 17:28:12.793622
//+ Revised: 	2026/11/24 07:47:56.769892
// -----------------------------------------------------------------------------

//! The Mission control layout's regions. All agents shows a grid of live tiles, with the review
//! and the documents beside it only when asked for (Files without an agent); an agent's tab shows
//! its conversation, review and documents as Supervisor does. The terminal is a drawer or a column in both.

use super::{
    arrangement::{Arrangement, OpenPanels, Squeeze, clamp_logged, known_regions},
    region::{Region, RegionId, TerminalDock},
    review_pane::ReviewPane,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct MissionLayout {
    /// Left-to-right order; every region exactly once (the terminal counts only as a column).
    #[serde(deserialize_with = "known_regions")]
    pub order: Vec<RegionId>,
    /// The review in an agent's tab, open by default as in Supervisor.
    pub agent_review: ReviewPane,
    /// The review beside the grid, closed until Files or Changes is asked for.
    pub grid_review: ReviewPane,
    #[serde(deserialize_with = "super::lenient::known")]
    pub terminal_dock: TerminalDock,
    pub terminal_column: Region,
    /// An agent's tab is shown rather than All agents. Not saved: sessions end with the run, so
    /// the window always opens on All agents.
    #[serde(skip)]
    pub showing_agent: bool,
}

impl MissionLayout {
    pub const REGIONS: [RegionId; 5] = [
        RegionId::Tiles,
        RegionId::Conversation,
        RegionId::Review,
        RegionId::Documents,
        RegionId::Terminal,
    ];

    /// The review of the tab shown now.
    pub fn pane(&self) -> &ReviewPane {
        if self.showing_agent {
            &self.agent_review
        } else {
            &self.grid_review
        }
    }

    pub fn pane_mut(&mut self) -> &mut ReviewPane {
        if self.showing_agent {
            &mut self.agent_review
        } else {
            &mut self.grid_review
        }
    }

    /// Both reviews' widths within their limits; [`Arrangement::normalize`] sees only the shown one.
    pub fn normalize_reviews(&mut self) {
        let review = self.limits(RegionId::Review);
        let documents = self.limits(RegionId::Documents);
        for pane in [&mut self.agent_review, &mut self.grid_review] {
            pane.review.width = clamp_logged(pane.review.width, review, "mission review");
            pane.documents.width =
                clamp_logged(pane.documents.width, documents, "mission documents");
        }
    }

    pub fn reviews_are_valid(&self) -> bool {
        let fits = |id: RegionId, width: f32| {
            let limits = self.limits(id);
            (limits.min..=limits.max).contains(&width)
        };
        [self.agent_review, self.grid_review].iter().all(|pane| {
            fits(RegionId::Review, pane.review.width)
                && fits(RegionId::Documents, pane.documents.width)
        })
    }
}

impl Default for MissionLayout {
    fn default() -> Self {
        Self {
            order: Self::REGIONS.to_vec(),
            agent_review: ReviewPane::default(),
            grid_review: ReviewPane::closed(),
            terminal_dock: TerminalDock::Bottom,
            terminal_column: Region::default_for(RegionId::Terminal),
            showing_agent: false,
        }
    }
}

impl Arrangement for MissionLayout {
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
            RegionId::Terminal => Some(self.terminal_column),
            _ => self.pane().region(id),
        }
    }

    fn region_mut(&mut self, id: RegionId) -> Option<&mut Region> {
        match id {
            RegionId::Terminal => Some(&mut self.terminal_column),
            _ => self.pane_mut().region_mut(id),
        }
    }

    /// The grid or the conversation, or the documents or review in wide review.
    fn flex(&self, open: OpenPanels) -> RegionId {
        match (self.pane().review_wide, self.showing_agent) {
            (true, _) => self.pane().wide_region(open),
            (false, true) => RegionId::Conversation,
            (false, false) => RegionId::Tiles,
        }
    }

    fn is_shown(&self, id: RegionId, open: OpenPanels) -> bool {
        let wide = self.pane().review_wide;
        match id {
            RegionId::Tiles => !self.showing_agent && !wide,
            RegionId::Conversation => self.showing_agent && !wide,
            RegionId::Review => self.pane().review_shown(open),
            RegionId::Documents => self.pane().documents_shown(open),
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

    /// The review shrinks first, then the documents and the terminal column.
    fn squeeze(&self, _open: OpenPanels) -> &'static [Squeeze] {
        &[
            Squeeze::Shrink(RegionId::Review),
            Squeeze::Shrink(RegionId::Documents),
            Squeeze::Shrink(RegionId::Terminal),
        ]
    }

    fn review_pane(&self) -> Option<&ReviewPane> {
        Some(self.pane())
    }

    fn review_pane_mut(&mut self) -> Option<&mut ReviewPane> {
        Some(self.pane_mut())
    }
}
