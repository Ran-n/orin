/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 14:19:29.422423
+ Revised: 	2026/12/23 17:25:51.688859
*/

//! The order the project's sessions are listed in: grouped by what they need from the developer,
//! each group in start order. Shortcuts count rows in this order, not in start order. Chats follow
//! under a group of their own.

use super::AgentList;
use gpui::{App, Context};
use orin_agents::{AgentGroup, AgentStatus};

/// The sessions' indices in each non-empty group, groups in display order.
pub fn group_rows(statuses: &[AgentStatus]) -> Vec<(AgentGroup, Vec<usize>)> {
    AgentGroup::ALL
        .into_iter()
        .map(|group| {
            let rows = (0..statuses.len())
                .filter(|index| statuses[*index].group() == group)
                .collect();
            (group, rows)
        })
        .filter(|(_, rows): &(AgentGroup, Vec<usize>)| !rows.is_empty())
        .collect()
}

/// Every session's index, top to bottom as listed.
pub fn display_order(statuses: &[AgentStatus]) -> Vec<usize> {
    group_rows(statuses)
        .into_iter()
        .flat_map(|(_, rows)| rows)
        .collect()
}

/// The next session after `selected` (in display order, wrapping) that needs the developer.
pub fn next_needing_you(statuses: &[AgentStatus], selected: Option<usize>) -> Option<usize> {
    let order = display_order(statuses);
    let start = selected.and_then(|selected| order.iter().position(|index| *index == selected));
    let after = start.map_or(0, |position| position + 1);
    (0..order.len())
        .map(|step| order[(after + step) % order.len()])
        .find(|index| statuses[*index].group() == AgentGroup::NeedsYou)
}

impl AgentList {
    /// The project's sessions' statuses, in start order; chats are listed apart.
    pub fn statuses(&self, cx: &App) -> Vec<AgentStatus> {
        self.project_sessions()
            .iter()
            .map(|tab| tab.view.read(cx).snapshot.status)
            .collect()
    }

    /// How many sessions, in every open project and the chats, are waiting on the developer.
    pub fn needing_you(&self, cx: &App) -> usize {
        self.every_tab()
            .filter(|tab| tab.view.read(cx).snapshot.status.group() == AgentGroup::NeedsYou)
            .count()
    }

    /// Select the `position`th row as listed (0 is the top one); nothing when there is none.
    pub fn select_listed(&mut self, position: usize, cx: &mut Context<Self>) {
        if let Some(index) = display_order(&self.statuses(cx)).get(position).copied() {
            self.select(index, cx);
        }
    }

    /// Put the keyboard in the selected session's message box. A selection changes which box is
    /// drawn, and keys sent to one no longer drawn would reach nothing.
    pub fn focus_selected(&self, window: &mut gpui::Window, cx: &App) {
        if let Some(index) = self.selected_session(cx) {
            window.focus(&self.agents[index].view.read(cx).composer.read(cx).focus);
        }
    }

    /// Whether a session listed after the selected one needs the developer.
    pub fn needs_you_further_down(&self, cx: &App) -> bool {
        let statuses = self.statuses(cx);
        let order = display_order(&statuses);
        let selected = self.selected_session(cx);
        let after = order.iter().position(|index| Some(*index) == selected);
        order
            .iter()
            .skip(after.map_or(0, |place| place + 1))
            .any(|index| statuses[*index].group() == AgentGroup::NeedsYou)
    }

    /// Select the next session that needs the developer, if any does.
    pub fn select_next_needing_you(&mut self, cx: &mut Context<Self>) {
        let selected = self.selected_session(cx);
        if let Some(index) = next_needing_you(&self.statuses(cx), selected) {
            self.select(index, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use AgentStatus::*;

    const MIXED: [AgentStatus; 5] = [Ready, WaitingPermission, Working, Failed, Stopped];

    #[test]
    fn unit_rows_are_grouped_by_need_and_keep_start_order() {
        assert_eq!(
            group_rows(&MIXED),
            [
                (AgentGroup::NeedsYou, vec![1, 3]),
                (AgentGroup::Working, vec![2]),
                (AgentGroup::Ready, vec![0, 4]),
            ]
        );
        assert_eq!(display_order(&MIXED), [1, 3, 2, 0, 4]);
        assert_eq!(
            group_rows(&[Ready, Ready]),
            [(AgentGroup::Ready, vec![0, 1])],
            "empty groups are left out"
        );
        assert!(group_rows(&[]).is_empty());
    }

    #[test]
    fn unit_the_next_agent_needing_you_wraps_around_in_listed_order() {
        assert_eq!(next_needing_you(&MIXED, Some(1)), Some(3));
        assert_eq!(
            next_needing_you(&MIXED, Some(3)),
            Some(1),
            "wraps to the top"
        );
        assert_eq!(next_needing_you(&MIXED, Some(0)), Some(1));
        assert_eq!(next_needing_you(&MIXED, None), Some(1));
        assert_eq!(next_needing_you(&[Ready, Working], Some(0)), None);
        assert_eq!(
            next_needing_you(&[Failed], Some(0)),
            Some(0),
            "the only one stays selected"
        );
    }
}
