/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 09:27:57.789393
+ Revised: 	2026/12/02 16:35:29.420409
*/

//! The conversation's virtual list kept in step with the session: each new snapshot replaces
//! only the rows it changed, and a conversation scrolled to its end keeps following new text, as
//! does one whose message was just sent (Settings › Agents › Scroll to the end when sending).
//!
//! Doesn't own: which rows there are and how they compare (`agent_layout/rows.rs`), drawing them
//! (`agent_layout/conversation.rs`), or when the window redraws (`redraw.rs`).

use super::{AgentView, replies::parsed_replies};
use crate::agent_layout::{
    day_line::{today, until_midnight},
    rows::{Built, Row, changed, day_rows, focus_rows, rows},
};
use gpui::{Context, ListAlignment, ListOffset, ListState, Task, px};
use orin_agents::AgentSnapshot;
use orin_settings::{ConversationView, MessageTimes};

/// How near its end (in pixels) the conversation must be scrolled to keep following new text.
const FOLLOW_MARGIN: f32 = 24.;
/// How far beyond the visible rows the conversation lays rows out, so scrolling shows no gaps.
const OVERDRAW: f32 = 600.;

/// Where a conversation is in being read.
#[derive(Default)]
pub struct Reading {
    /// A message just went: the next snapshot scrolls to the end, wherever the list was.
    pub(super) follow_next: bool,
    /// The message row pinned above its reply when last looked at, so a scroll redraws only when
    /// it changes.
    pub pinned: Option<usize>,
    /// Reads the day lines again at local midnight, while the view lives.
    midnight: Option<Task<()>>,
}

/// An empty list for a conversation of `rows` rows, at its top.
pub fn list(rows: usize) -> ListState {
    ListState::new(rows, ListAlignment::Top, px(OVERDRAW))
}

impl AgentView {
    /// Take in a new snapshot: parse what changed in the replies, replace the rows it changed,
    /// and stay at the end if the conversation was there.
    pub(super) fn take_snapshot(&mut self, snapshot: AgentSnapshot) {
        let follow = self.at_end() || std::mem::take(&mut self.reading.follow_next);
        // What a click was refused for no longer applies once the session has moved on.
        if snapshot.status != self.snapshot.status || snapshot.error != self.snapshot.error {
            self.error = None;
        }
        let replies = parsed_replies(
            &self.snapshot.messages,
            self.replies.clone(),
            &snapshot.messages,
        );
        let rows = self.shaped_from(rows(&snapshot, &replies), &snapshot);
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
        self.sending.since_snapshot = false;
        if follow {
            self.scroll_to_end();
        }
    }

    /// `full` as the chosen view shows it: every row, or the focus view's.
    pub(super) fn shaped(&self, full: Vec<Row>) -> Vec<Row> {
        self.shaped_from(full, &self.snapshot)
    }

    /// `full`, the rows of `snapshot`, with the day lines when times are shown, and folded as the
    /// focus view folds them when it is on.
    fn shaped_from(&self, full: Vec<Row>, snapshot: &AgentSnapshot) -> Vec<Row> {
        let dated = match self.chat.message_times {
            MessageTimes::Shown => {
                let (today, zone) = today();
                day_rows(full, snapshot, (today, &zone))
            }
            MessageTimes::Hidden => full,
        };
        match self.chat.conversation_view {
            ConversationView::Full => dated,
            ConversationView::Focus => focus_rows(dated, &self.open),
        }
    }

    /// Build the rows again from the snapshot, keeping the same message at the top: after the
    /// view changes or a turn's steps open or shut in the focus view.
    pub(super) fn reshape_rows(&mut self) {
        let top = self.list.logical_scroll_top();
        let anchor = self.rows.get(top.item_ix).map(Row::message);
        let rows = self.shaped(rows(&self.snapshot, &self.replies));
        let at = anchor
            .and_then(|message| rows.iter().position(|row| row.message() == message))
            .unwrap_or(0);
        self.list.splice(0..self.rows.len(), rows.len());
        self.rows = rows;
        self.list.scroll_to(ListOffset {
            item_ix: at,
            offset_in_item: px(0.),
        });
    }

    /// Once, the first time the view is polled: at each local midnight, build the rows again so
    /// "Today" becomes "Yesterday" and a new day gets its line. The task goes with the view.
    pub(super) fn redraw_at_midnight(&mut self, cx: &mut Context<Self>) {
        if self.reading.midnight.is_some() {
            return;
        }
        let task = cx.spawn(async move |view, cx| {
            loop {
                cx.background_executor().timer(until_midnight()).await;
                let reshaped = view.update(cx, |view, cx| {
                    view.reshape_rows();
                    cx.notify();
                });
                if reshaped.is_err() {
                    break;
                }
            }
        });
        self.reading.midnight = Some(task);
    }

    /// Show the conversation's end.
    pub(super) fn scroll_to_end(&self) {
        self.list.scroll_to(ListOffset {
            item_ix: self.list.item_count(),
            offset_in_item: px(0.),
        });
    }

    /// The conversation's list for `rows` rows, redrawing the view when a scroll changes which
    /// message is pinned above its reply, and only then.
    pub(super) fn followed_list(rows: usize, cx: &mut Context<Self>) -> ListState {
        let list = list(rows);
        let view = cx.weak_entity();
        list.set_scroll_handler(move |event, _, cx| {
            // A view already gone has nothing left to pin. The list is borrowed while it tells of
            // a scroll, so the top row comes from the event, never from the list itself.
            let top = event.visible_range.start;
            let _ = view.update(cx, |view, cx| {
                let pinned = view.pinned_at(top);
                if pinned != view.reading.pinned {
                    view.reading.pinned = pinned;
                    cx.notify();
                }
            });
        });
        list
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
