// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 09:27:57.789393
//+ Revised: 	2026/11/24 07:48:42.361169
// -----------------------------------------------------------------------------

//! The conversation's virtual list kept in step with the session: each new snapshot replaces
//! only the rows it changed, and a conversation scrolled to its end keeps following new text.
//!
//! Doesn't own: which rows there are and how they compare (`agent_layout/rows.rs`), drawing them
//! (`agent_layout/conversation.rs`), or when the window redraws (`redraw.rs`).

use super::{AgentView, replies::parsed_replies};
use crate::agent_layout::rows::{Built, changed, rows};
use gpui::{ListAlignment, ListOffset, ListState, px};
use orin_agents::AgentSnapshot;

/// How near its end (in pixels) the conversation must be scrolled to keep following new text.
const FOLLOW_MARGIN: f32 = 24.;
/// How far beyond the visible rows the conversation lays rows out, so scrolling shows no gaps.
const OVERDRAW: f32 = 600.;

/// An empty list for a conversation of `rows` rows, at its top.
pub fn list(rows: usize) -> ListState {
    ListState::new(rows, ListAlignment::Top, px(OVERDRAW))
}

impl AgentView {
    /// Take in a new snapshot: parse what changed in the replies, replace the rows it changed,
    /// and stay at the end if the conversation was there.
    pub(super) fn take_snapshot(&mut self, snapshot: AgentSnapshot) {
        let follow = self.at_end();
        // What a click was refused for no longer applies once the session has moved on.
        if snapshot.status != self.snapshot.status || snapshot.error != self.snapshot.error {
            self.error = None;
        }
        let replies = parsed_replies(
            &self.snapshot.messages,
            self.replies.clone(),
            &snapshot.messages,
        );
        let rows = rows(&snapshot, &replies);
        let old = Built {
            rows: &self.rows,
            snapshot: &self.snapshot,
            replies: &self.replies,
        };
        let new = Built {
            rows: &rows,
            snapshot: &snapshot,
            replies: &replies,
        };
        let (range, count) = changed(old, new);
        self.list.splice(range, count);
        self.rows = rows;
        self.replies = replies;
        self.snapshot = snapshot;
        if follow {
            self.list.scroll_to(ListOffset {
                item_ix: self.list.item_count(),
                offset_in_item: px(0.),
            });
        }
    }

    /// The conversation is scrolled to its end, or near enough to keep following new text.
    fn at_end(&self) -> bool {
        let end = self.list.max_offset_for_scrollbar().height;
        let scrolled = -self.list.scroll_px_offset_for_scrollbar().y;
        scrolled + px(FOLLOW_MARGIN) >= end
    }

    /// Measure every row again, keeping the scroll position: after something outside the
    /// snapshot (an opened tool run or reasoning) changes how rows draw.
    pub fn remeasure_rows(&self) {
        let top = self.list.logical_scroll_top();
        let count = self.list.item_count();
        self.list.splice(0..count, count);
        self.list.scroll_to(top);
    }
}
