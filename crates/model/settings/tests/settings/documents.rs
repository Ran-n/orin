// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:00:45.692112
//+ Revised: 	2026/11/24 07:47:59.970694
// -----------------------------------------------------------------------------

//! The documents region: on screen only while a document is open and it isn't hidden, kept apart
//! from the review's listing, and added to files saved before it existed.

use super::*;
use orin_settings::{Layout, MissionLayout, Squeeze};

fn shown(layout: &dyn Arrangement, open: OpenPanels) -> Vec<RegionId> {
    layout
        .order()
        .iter()
        .copied()
        .filter(|id| layout.is_shown(*id, open))
        .collect()
}

#[test]
fn the_documents_are_placed_beside_the_listing_while_one_is_open() {
    let mut supervisor = SupervisorLayout::default();
    assert_eq!(
        shown(&supervisor, OpenPanels::NONE),
        [RegionId::Agents, RegionId::Conversation, RegionId::Review]
    );
    assert_eq!(
        shown(&supervisor, OpenPanels::DOCUMENTS),
        [
            RegionId::Agents,
            RegionId::Conversation,
            RegionId::Review,
            RegionId::Documents
        ]
    );
    supervisor.pane.documents.visible = false;
    assert!(!supervisor.is_shown(RegionId::Documents, OpenPanels::DOCUMENTS));
    assert!(supervisor.is_shown(RegionId::Review, OpenPanels::DOCUMENTS));
}

#[test]
fn hiding_the_listing_leaves_the_documents() {
    let mut supervisor = SupervisorLayout::default();
    supervisor.pane.toggle();
    assert_eq!(
        shown(&supervisor, OpenPanels::DOCUMENTS),
        [
            RegionId::Agents,
            RegionId::Conversation,
            RegionId::Documents
        ]
    );
}

#[test]
fn a_document_counts_as_open_with_a_tab_or_a_file_from_before_tabs() {
    let mut settings = WorkspaceSettings::default();
    assert_eq!(settings.open_panels(), OpenPanels::NONE);
    settings.selected_file = Some(PathBuf::from("a.rs"));
    assert_eq!(settings.open_panels(), OpenPanels::DOCUMENTS);
    settings.selected_file = None;
    settings.layout.workbench.groups.tabs[0].push(PathBuf::from("a.rs"));
    assert_eq!(settings.open_panels(), OpenPanels::DOCUMENTS);
    settings.forget_open_files();
    assert_eq!(settings.open_panels(), OpenPanels::NONE);
    settings.layout.terminal_open = true;
    assert_eq!(settings.open_panels(), OpenPanels::TERMINAL);
}

#[test]
fn regression_a_document_in_the_second_group_counts_as_open() {
    let mut settings = WorkspaceSettings::default();
    settings.layout.workbench.groups.tabs[1].push(PathBuf::from("b.rs"));
    assert_eq!(settings.open_panels(), OpenPanels::DOCUMENTS);
    settings.layout.workbench.groups.tabs[1].clear();
    settings.layout.workbench.groups.second.selected_file = Some(PathBuf::from("b.rs"));
    assert_eq!(settings.open_panels(), OpenPanels::DOCUMENTS);
}

#[test]
fn wide_review_gives_the_width_to_the_documents_while_they_are_shown() {
    let mut supervisor = SupervisorLayout::default();
    supervisor.pane.toggle_wide();
    assert_eq!(supervisor.flex(OpenPanels::NONE), RegionId::Review);
    assert_eq!(supervisor.flex(OpenPanels::DOCUMENTS), RegionId::Documents);
    assert_eq!(
        shown(&supervisor, OpenPanels::DOCUMENTS),
        [RegionId::Agents, RegionId::Review, RegionId::Documents]
    );
    supervisor.pane.documents.visible = false;
    assert_eq!(supervisor.flex(OpenPanels::DOCUMENTS), RegionId::Review);
    let mut mission = MissionLayout {
        showing_agent: true,
        ..MissionLayout::default()
    };
    mission.pane_mut().toggle_wide();
    assert_eq!(mission.flex(OpenPanels::DOCUMENTS), RegionId::Documents);
}

#[test]
fn regression_widening_the_documents_leaves_a_hidden_listing_hidden() {
    // Widening used to show the listing the user had hidden.
    let mut supervisor = SupervisorLayout::default();
    supervisor.pane.toggle();
    for wide in [true, false] {
        supervisor.pane.toggle_wide();
        assert_eq!(supervisor.pane.review_wide, wide);
        assert!(!supervisor.is_shown(RegionId::Review, OpenPanels::DOCUMENTS));
        assert!(supervisor.is_shown(RegionId::Documents, OpenPanels::DOCUMENTS));
    }
    let mut mission = MissionLayout::default();
    mission.pane_mut().documents.visible = true;
    mission.pane_mut().toggle_wide();
    assert!(!mission.is_shown(RegionId::Review, OpenPanels::DOCUMENTS));
    assert!(
        mission.is_shown(RegionId::Review, OpenPanels::NONE),
        "it fills the window"
    );
}

#[test]
fn the_listing_is_hidden_and_shown_beside_documents_that_stay_wide() {
    let open = OpenPanels::DOCUMENTS;
    let mut pane = SupervisorLayout::default().pane;
    pane.toggle_wide();
    for shown in [false, true] {
        pane.toggle_beside(open);
        assert_eq!((pane.review_shown(open), pane.review_wide), (shown, true));
    }
    pane.review.visible = false;
    pane.show_beside(open);
    assert_eq!((pane.review_shown(open), pane.review_wide), (true, true));
}

#[test]
fn hiding_or_showing_a_review_that_fills_the_window_ends_wide_review() {
    let open = OpenPanels::NONE;
    let mut pane = SupervisorLayout::default().pane;
    pane.toggle_wide();
    pane.toggle_beside(open);
    assert_eq!((pane.review_shown(open), pane.review_wide), (false, false));
    pane.toggle_wide();
    pane.show_beside(open);
    assert_eq!((pane.review_shown(open), pane.review_wide), (true, false));
}

#[test]
fn the_agents_or_the_documents_step_aside_by_what_was_asked_for_last() {
    let mut supervisor = SupervisorLayout::default();
    let last = |layout: &SupervisorLayout, open| *layout.squeeze(open).last().unwrap();
    let narrows = Squeeze::Shrink(RegionId::Agents);
    assert_eq!(last(&supervisor, OpenPanels::NONE), narrows);
    let hides = Squeeze::Hide(RegionId::Agents);
    assert_eq!(last(&supervisor, OpenPanels::DOCUMENTS), hides);
    supervisor.prefer(Some(RegionId::Agents));
    supervisor.prefer(Some(RegionId::Review));
    let hides = Squeeze::Hide(RegionId::Documents);
    assert_eq!(last(&supervisor, OpenPanels::DOCUMENTS), hides);
    for ends in [Some(RegionId::Documents), None] {
        supervisor.prefer(Some(RegionId::Agents));
        supervisor.prefer(ends);
        assert!(!supervisor.prefer_agents, "{ends:?}");
    }
    supervisor.pane.documents.visible = false;
    assert_eq!(last(&supervisor, OpenPanels::DOCUMENTS), narrows);
}

#[test]
fn the_grid_opens_its_documents_only_when_asked_and_an_agent_tab_keeps_its_own() {
    let mut mission = MissionLayout::default();
    assert_eq!(shown(&mission, OpenPanels::DOCUMENTS), [RegionId::Tiles]);
    mission.region_mut(RegionId::Documents).unwrap().visible = true;
    assert_eq!(
        shown(&mission, OpenPanels::DOCUMENTS),
        [RegionId::Tiles, RegionId::Documents]
    );
    mission.showing_agent = true;
    mission.region_mut(RegionId::Documents).unwrap().width = 600.0;
    assert_eq!(mission.agent_review.documents.width, 600.0);
    assert_ne!(mission.grid_review.documents.width, 600.0);
}

#[test]
fn both_tabs_documents_widths_are_kept_within_limits() {
    let mut layout = Layout::default();
    layout.mission.grid_review.documents.width = 5.0;
    assert!(!layout.is_valid());
    layout.normalize();
    assert_eq!(
        layout.mission.grid_review.documents.width,
        RegionId::Documents.limits().min
    );
    assert!(layout.is_valid());
}

#[test]
fn migration_a_file_from_before_the_documents_keeps_its_order_and_opens_on_files() {
    let json = serde_json::json!({
        "schema_version": 3,
        "layout": {
            "supervisor": {
                "order": ["review", "agents", "conversation", "terminal"],
                "review_tab": "file",
                "tree_beside_file": false,
                "tree_width": 1.0,
            },
            "mission": {"order": ["conversation", "tiles", "review", "terminal"]},
        },
    });
    let layout = WorkspaceSettings::from_json(json).unwrap().layout;
    assert_eq!(
        layout.supervisor.order,
        [
            RegionId::Review,
            RegionId::Documents,
            RegionId::Agents,
            RegionId::Conversation,
            RegionId::Terminal
        ]
    );
    assert_eq!(layout.supervisor.pane.review_tab, ReviewTab::Files);
    assert!(layout.supervisor.pane.documents.visible);
    assert_eq!(
        layout.mission.order,
        [
            RegionId::Conversation,
            RegionId::Tiles,
            RegionId::Review,
            RegionId::Documents,
            RegionId::Terminal
        ]
    );
}

#[test]
fn the_workbench_has_its_editor_and_no_documents_region() {
    let mut workbench = WorkbenchLayout::default();
    assert!(!workbench.is_shown(RegionId::Documents, OpenPanels::DOCUMENTS));
    assert!(workbench.region_mut(RegionId::Documents).is_none());
    for (asked, prefers) in [
        (Some(RegionId::Sidebar), true),
        (Some(RegionId::Terminal), true),
        (Some(RegionId::Agents), false),
    ] {
        workbench.prefer(asked);
        assert_eq!(workbench.prefer_sidebar, prefers, "{asked:?}");
    }
    workbench.prefer(Some(RegionId::Sidebar));
    workbench.prefer(None);
    assert!(!workbench.prefer_sidebar);
}
