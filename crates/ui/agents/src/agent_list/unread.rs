/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.664172
+ Revised: 	2026/12/23 17:25:53.116276
*/

//! Sessions with news the user hasn't seen: one becomes unread when, while another is shown, its
//! turn ends or it starts asking; showing it marks it read. **Mark as unread** marks one at once,
//! and it stays so until the user shows another session and comes back.
//!
//! Doesn't own: the dot and bold title (the row, the tabs and the tiles draw them) or the menu
//! entry (`orin-ui-workspace` `menus/agent_row_menu.rs`). Unread marks last while Orin runs.

use super::AgentList;
use crate::theme;
use gpui::{App, Context, Div, EntityId, div, prelude::*, rgb};
use orin_agents::AgentStatus;
use std::collections::{HashMap, HashSet};

/// Which sessions are unread, the status each had when last looked at, and the one shown.
#[derive(Default)]
pub(super) struct UnreadMarks {
    news: HashSet<EntityId>,
    statuses: HashMap<EntityId, AgentStatus>,
    shown: Option<EntityId>,
}

/// Whether going from `before` to `now` is news: a turn ended, or the session started asking.
pub(super) fn is_news(before: AgentStatus, now: AgentStatus) -> bool {
    if before == now {
        return false;
    }
    // A turn answered from a tile can go from asking to ready between two looks.
    let busy = matches!(
        before,
        AgentStatus::Working | AgentStatus::WaitingPermission | AgentStatus::Cancelling
    );
    let ended = busy
        && matches!(
            now,
            AgentStatus::Ready | AgentStatus::Stopped | AgentStatus::Failed
        );
    let asks = matches!(
        now,
        AgentStatus::WaitingPermission | AgentStatus::AuthRequired
    );
    ended || asks
}

/// The unread mark: a small dot in the accent colour.
pub fn unread_dot() -> Div {
    div()
        .flex_shrink_0()
        .size(theme::scaled(UNREAD_DOT))
        .rounded_full()
        .bg(rgb(theme::colors().accent))
}

/// The unread dot's size, a little smaller than the status dot so the two never look alike.
const UNREAD_DOT: f32 = 6.0;

impl UnreadMarks {
    /// Whether any session has news.
    pub(super) fn any(&self) -> bool {
        !self.news.is_empty()
    }

    /// Note `session`'s status: news while another session is shown marks it unread.
    fn note(&mut self, session: EntityId, status: AgentStatus) {
        let before = self.statuses.insert(session, status);
        let news = before.is_some_and(|before| is_news(before, status));
        if news && self.shown != Some(session) {
            self.news.insert(session);
        }
    }

    /// `session` is the one shown now: when it wasn't before, it is read.
    fn show(&mut self, session: Option<EntityId>) {
        if self.shown != session {
            self.shown = session;
            if let Some(session) = session {
                self.news.remove(&session);
            }
        }
    }

    /// Forget sessions no longer open.
    fn keep_only(&mut self, open: &HashSet<EntityId>) {
        self.news.retain(|session| open.contains(session));
        self.statuses.retain(|session, _| open.contains(session));
    }
}

impl AgentList {
    /// Whether the session at `index` has news the user hasn't seen.
    pub fn is_unread(&self, index: usize) -> bool {
        self.agents
            .get(index)
            .is_some_and(|tab| self.unread.news.contains(&tab.view.entity_id()))
    }

    /// Mark the session at `index` unread, even while it is shown.
    pub fn mark_unread(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(tab) = self.agents.get(index) {
            self.unread.news.insert(tab.view.entity_id());
            cx.notify();
        }
    }

    /// Follow the sessions' statuses and which one is shown; a change of the marks redraws.
    pub(super) fn follow_unread(&mut self, cx: &mut Context<Self>) {
        let before = self.unread.news.clone();
        self.note_unread(cx);
        if self.unread.news != before {
            cx.notify();
        }
    }

    fn note_unread(&mut self, cx: &App) {
        let selected = self.selected_session(cx);
        let shown = selected
            // Nobody sees the selected session of a project set aside.
            .filter(|_| !self.is_in_background())
            .map(|index| self.agents[index].view.entity_id());
        self.unread.show(shown);
        let statuses: Vec<(EntityId, AgentStatus)> = self
            .project_sessions()
            .iter()
            .map(|tab| (tab.view.entity_id(), tab.view.read(cx).snapshot.status))
            .collect();
        for &(session, status) in &statuses {
            self.unread.note(session, status);
        }
        let open: HashSet<EntityId> = statuses.iter().map(|(session, _)| *session).collect();
        self.unread.keep_only(&open);
    }
}

#[cfg(test)]
mod tests {
    use super::{UnreadMarks, is_news};
    use gpui::EntityId;
    use orin_agents::AgentStatus::*;

    #[test]
    fn unit_a_turn_ending_or_a_question_is_news() {
        for now in [Ready, Stopped, Failed] {
            assert!(is_news(Working, now), "{now:?}");
        }
        assert!(is_news(Working, WaitingPermission));
        assert!(
            is_news(WaitingPermission, Ready),
            "a question answered and the turn over between two looks"
        );
        assert!(is_news(Ready, AuthRequired));
        assert!(
            !is_news(Starting, Ready),
            "a session starting has nothing to read"
        );
        assert!(!is_news(Ready, Working));
        assert!(!is_news(Ready, Ready));
    }

    #[test]
    fn unit_news_marks_unread_only_while_another_is_shown() {
        let (one, two) = (EntityId::from(1u64), EntityId::from(2u64));
        let mut marks = UnreadMarks::default();
        marks.show(Some(one));
        for session in [one, two] {
            marks.note(session, Working);
            marks.note(session, Ready);
        }
        assert!(!marks.news.contains(&one), "the shown one was seen");
        assert!(marks.news.contains(&two));
        marks.show(Some(two));
        assert!(!marks.news.contains(&two), "showing it reads it");
    }

    #[test]
    fn unit_marked_unread_while_shown_stays_until_shown_again() {
        let one = EntityId::from(1u64);
        let mut marks = UnreadMarks::default();
        marks.show(Some(one));
        marks.news.insert(one);
        marks.show(Some(one));
        assert!(marks.news.contains(&one), "still shown: still unread");
        marks.show(None);
        marks.show(Some(one));
        assert!(!marks.news.contains(&one));
    }
}
