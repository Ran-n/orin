// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 17:28:12.941100
//+ Revised: 	2026/11/23 16:00:48.228469
// -----------------------------------------------------------------------------

//! Mission control's regions: All agents is the grid alone, an agent's tab is Supervisor's
//! conversation and review, each tab keeps its own review, and the open tab isn't saved.

use super::*;
use orin_settings::MissionLayout;

fn shown(mission: &MissionLayout) -> Vec<RegionId> {
    mission
        .order
        .iter()
        .copied()
        .filter(|id| mission.is_shown(*id, OpenPanels::NONE))
        .collect()
}

#[test]
fn all_agents_is_the_grid_and_an_agent_tab_is_conversation_and_review() {
    let mut mission = MissionLayout::default();
    assert_eq!(shown(&mission), [RegionId::Tiles]);
    assert_eq!(mission.flex(OpenPanels::NONE), RegionId::Tiles);
    mission.showing_agent = true;
    assert_eq!(shown(&mission), [RegionId::Conversation, RegionId::Review]);
    assert_eq!(mission.flex(OpenPanels::NONE), RegionId::Conversation);
    mission.pane_mut().toggle_wide();
    assert_eq!(shown(&mission), [RegionId::Review]);
    assert_eq!(mission.flex(OpenPanels::NONE), RegionId::Review);
}

#[test]
fn each_tab_keeps_its_own_review() {
    let mut mission = MissionLayout::default();
    mission.pane_mut().show();
    mission.pane_mut().review_tab = ReviewTab::Files;
    assert_eq!(
        shown(&mission),
        [RegionId::Tiles, RegionId::Review],
        "Files beside the grid"
    );
    mission.showing_agent = true;
    mission.pane_mut().toggle();
    assert!(
        !mission.agent_review.is_shown(),
        "hidden in the agent's tab"
    );
    assert!(mission.grid_review.is_shown(), "still beside the grid");
}

#[test]
fn mission_control_round_trips_without_its_open_tab() {
    let mut settings = WorkspaceSettings::default();
    settings.layout.kind = LayoutKind::MissionControl;
    let mission = &mut settings.layout.mission;
    mission.showing_agent = true;
    mission.agent_review.review.width = 500.0;
    mission.move_region(RegionId::Terminal, 0);
    mission.terminal_dock = TerminalDock::Column;
    let loaded = WorkspaceSettings::from_json(serde_json::to_value(&settings).unwrap()).unwrap();
    assert_eq!(loaded.layout.kind, LayoutKind::MissionControl);
    assert!(
        !loaded.layout.mission.showing_agent,
        "a restart opens All agents"
    );
    settings.layout.mission.showing_agent = false;
    assert_eq!(loaded.layout.mission, settings.layout.mission);
}

#[test]
fn both_reviews_are_kept_within_limits_and_reset_keeps_the_open_tab() {
    let mut settings = WorkspaceSettings::default();
    settings.layout.kind = LayoutKind::MissionControl;
    settings.layout.mission.grid_review.review.width = 5.0;
    assert!(
        !settings.layout.is_valid(),
        "the hidden tab's review is checked too"
    );
    settings.layout.normalize();
    assert_eq!(
        settings.layout.mission.grid_review.review.width,
        RegionId::Review.limits().min
    );
    settings.layout.mission.showing_agent = true;
    settings.layout.mission.agent_review.review.visible = false;
    settings.layout.reset_current();
    assert!(settings.layout.mission.showing_agent);
    assert!(settings.layout.mission.agent_review.review.visible);
}

#[test]
fn the_review_is_reached_through_the_chosen_layout() {
    let mut settings = WorkspaceSettings::default();
    assert!(
        settings.layout.review_pane().is_some(),
        "Supervisor has one"
    );
    settings.layout.kind = LayoutKind::Workbench;
    assert!(
        settings.layout.review_pane().is_none(),
        "Workbench has none"
    );
    settings.layout.kind = LayoutKind::MissionControl;
    settings.layout.review_pane_mut().unwrap().review_tab = ReviewTab::Changes;
    assert_eq!(
        settings.layout.mission.grid_review.review_tab,
        ReviewTab::Changes
    );
}
