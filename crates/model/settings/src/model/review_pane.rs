// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 17:28:12.868134
//+ Revised: 	2026/11/24 07:47:58.144677
// -----------------------------------------------------------------------------

//! The review region's choices in a layout that has one: its width and visibility, the tab it
//! shows, the documents beside it, and wide review. Supervisor has one; Mission control has one
//! per tab kind.

use super::{
    arrangement::{DocumentsState, OpenPanels},
    region::{Region, RegionId, ReviewTab},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct ReviewPane {
    /// The listings: Changes and Files.
    pub review: Region,
    /// The open documents, in a region of their own so picking a listing never hides one.
    pub documents: Region,
    /// The documents (the review while none is shown) take the place of the region that
    /// otherwise fills the window.
    pub review_wide: bool,
    #[serde(deserialize_with = "super::lenient::known")]
    pub review_tab: ReviewTab,
}

impl Default for ReviewPane {
    fn default() -> Self {
        Self {
            review: Region::default_for(RegionId::Review),
            documents: Region::default_for(RegionId::Documents),
            review_wide: false,
            review_tab: ReviewTab::Files,
        }
    }
}

impl ReviewPane {
    /// Closed and on Files: a review and documents that show only when asked for.
    pub fn closed() -> Self {
        let mut pane = Self::default();
        pane.review.visible = false;
        pane.documents.visible = false;
        pane
    }

    /// Whether the review would be placed with no document shown; wide review counts. Where
    /// documents can be open, ask [`Self::review_shown`].
    pub fn is_shown(&self) -> bool {
        self.review_shown(OpenPanels::NONE)
    }

    /// Whether the review is placed: it isn't hidden, or it is the one region filling the window.
    /// Wide documents fill it themselves, so a listing hidden beside them stays hidden.
    pub fn review_shown(&self, open: OpenPanels) -> bool {
        self.review.visible || (self.review_wide && !self.documents_shown(open))
    }

    /// Whether the documents are placed: one is open and they aren't hidden.
    pub fn documents_shown(&self, open: OpenPanels) -> bool {
        self.documents.visible && open.documents == DocumentsState::Open
    }

    /// The region that fills the window in wide review.
    pub fn wide_region(&self, open: OpenPanels) -> RegionId {
        if self.documents_shown(open) {
            RegionId::Documents
        } else {
            RegionId::Review
        }
    }

    /// The width and visibility of `id`, when it is one of the pane's regions.
    pub fn region(&self, id: RegionId) -> Option<Region> {
        match id {
            RegionId::Review => Some(self.review),
            RegionId::Documents => Some(self.documents),
            _ => None,
        }
    }

    pub fn region_mut(&mut self, id: RegionId) -> Option<&mut Region> {
        match id {
            RegionId::Review => Some(&mut self.review),
            RegionId::Documents => Some(&mut self.documents),
            _ => None,
        }
    }

    /// Hide or show the review (Ctrl+Alt+B). Hiding it also ends wide review.
    pub fn toggle(&mut self) {
        self.review.visible = !self.is_shown();
        self.review_wide = false;
    }

    /// Show the review whatever it was, beside the filling region rather than wide.
    pub fn show(&mut self) {
        self.review.visible = true;
        self.review_wide = false;
    }

    /// Hide or show the review as [`Self::toggle`] does, leaving documents that fill the window
    /// as they are: the two panels are hidden, shown and widened independently.
    pub fn toggle_beside(&mut self, open: OpenPanels) {
        self.review.visible = !self.review_shown(open);
        self.end_wide_review(open);
    }

    /// Show the review as [`Self::show`] does, leaving documents that fill the window wide.
    pub fn show_beside(&mut self, open: OpenPanels) {
        self.review.visible = true;
        self.end_wide_review(open);
    }

    /// Give the filling region's width to the documents (the review while none is shown), or give
    /// it back (Ctrl+Shift+Enter). Whether the review itself is hidden stays the user's choice.
    pub fn toggle_wide(&mut self) {
        self.review_wide = !self.review_wide;
    }

    /// End wide review when it is the review, not the documents, that is wide.
    fn end_wide_review(&mut self, open: OpenPanels) {
        self.review_wide = self.review_wide && self.documents_shown(open);
    }
}
