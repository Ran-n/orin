// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 18:27:10.560437
//+ Revised: 	2026/11/23 16:00:48.030769
// -----------------------------------------------------------------------------

//! What each layout places and how it gives way: shown regions with the terminal open and closed
//! in each dock, the region that fills, the squeeze order, the review each layout has, the names
//! shown for layouts, regions and options, and repairs of sizes that aren't numbers.

use super::*;
use orin_settings::{Layout, MissionLayout, Squeeze};

fn shown(arrangement: &dyn Arrangement, open: OpenPanels) -> Vec<RegionId> {
    arrangement
        .order()
        .iter()
        .copied()
        .filter(|id| arrangement.is_shown(*id, open))
        .collect()
}

#[test]
fn supervisor_places_its_regions_and_gives_way_review_first() {
    let mut supervisor = SupervisorLayout::default();
    // The terminal starts as a 320 px column at the right, the owner's "terminal on the far right".
    assert_eq!(
        shown(&supervisor, OpenPanels::TERMINAL),
        [
            RegionId::Agents,
            RegionId::Conversation,
            RegionId::Review,
            RegionId::Terminal
        ]
    );
    assert_eq!(supervisor.terminal_dock(), TerminalDock::Column);
    assert_eq!(supervisor.region(RegionId::Terminal).unwrap().width, 320.);
    supervisor.set_terminal_dock(TerminalDock::Bottom);
    assert_eq!(
        shown(&supervisor, OpenPanels::TERMINAL),
        [RegionId::Agents, RegionId::Conversation, RegionId::Review]
    );
    supervisor.set_terminal_dock(TerminalDock::Column);
    assert!(supervisor.is_shown(RegionId::Terminal, OpenPanels::TERMINAL));
    assert!(!supervisor.is_shown(RegionId::Terminal, OpenPanels::NONE));
    assert!(
        !supervisor.is_shown(RegionId::Editor, OpenPanels::TERMINAL),
        "not a Supervisor region"
    );
    supervisor.region_mut(RegionId::Agents).unwrap().visible = false;
    assert!(
        supervisor.region(RegionId::Conversation).is_none(),
        "the conversation fills"
    );
    assert!(supervisor.region_mut(RegionId::Sidebar).is_none());
    supervisor.review_pane_mut().unwrap().toggle_wide();
    assert_eq!(supervisor.flex(OpenPanels::NONE), RegionId::Review);
    assert_eq!(shown(&supervisor, OpenPanels::NONE), [RegionId::Review]);
    assert_eq!(
        supervisor.squeeze(OpenPanels::NONE)[0],
        Squeeze::Shrink(RegionId::Review)
    );
    assert!(supervisor.review_pane().unwrap().review_wide);
}

#[test]
fn supervisor_keeps_a_saved_bottom_dock_and_new_files_start_with_a_column() {
    let saved: SupervisorLayout = serde_json::from_str(r#"{"terminal_dock":"bottom"}"#).unwrap();
    assert_eq!(
        saved.terminal_dock(),
        TerminalDock::Bottom,
        "a saved choice is kept"
    );
    let unsaved: SupervisorLayout = serde_json::from_str("{}").unwrap();
    assert_eq!(unsaved.terminal_dock(), TerminalDock::Column);
}

#[test]
fn workbench_places_its_regions_and_hides_the_terminal_first() {
    let mut workbench = WorkbenchLayout::default();
    assert_eq!(
        shown(&workbench, OpenPanels::TERMINAL),
        [
            RegionId::Sidebar,
            RegionId::Editor,
            RegionId::Agents,
            RegionId::Terminal
        ]
    );
    workbench.set_terminal_dock(TerminalDock::Bottom);
    assert_eq!(workbench.terminal_dock(), TerminalDock::Bottom);
    workbench.agents_as = AgentsPlacement::EditorTabs;
    assert_eq!(
        shown(&workbench, OpenPanels::TERMINAL),
        [RegionId::Sidebar, RegionId::Editor]
    );
    assert!(
        !workbench.is_shown(RegionId::Review, OpenPanels::TERMINAL),
        "not a Workbench region"
    );
    assert!(workbench.review_pane().is_none());
    assert_eq!(
        workbench.squeeze(OpenPanels::NONE),
        [
            Squeeze::Hide(RegionId::Terminal),
            Squeeze::Hide(RegionId::Sidebar),
            Squeeze::Shrink(RegionId::Agents)
        ]
    );
}

#[test]
fn mission_control_docks_the_terminal_and_shrinks_the_review_first() {
    let mut mission = MissionLayout::default();
    assert_eq!(
        mission.terminal_dock(),
        TerminalDock::Bottom,
        "the drawer spans the body"
    );
    mission.set_terminal_dock(TerminalDock::Column);
    assert_eq!(
        shown(&mission, OpenPanels::TERMINAL),
        [RegionId::Tiles, RegionId::Terminal]
    );
    mission.region_mut(RegionId::Terminal).unwrap().width = 300.0;
    assert_eq!(mission.region(RegionId::Terminal).unwrap().width, 300.0);
    assert!(mission.region(RegionId::Tiles).is_none(), "the grid fills");
    assert!(mission.region_mut(RegionId::Tiles).is_none());
    assert!(
        !mission.is_shown(RegionId::Agents, OpenPanels::TERMINAL),
        "no agents list"
    );
    assert_eq!(
        mission.squeeze(OpenPanels::NONE),
        [
            Squeeze::Shrink(RegionId::Review),
            Squeeze::Shrink(RegionId::Documents),
            Squeeze::Shrink(RegionId::Terminal)
        ]
    );
    mission.review_pane_mut().unwrap().review_tab = ReviewTab::Changes;
    assert_eq!(
        mission.review_pane().unwrap().review_tab,
        ReviewTab::Changes
    );
}

#[test]
fn every_layout_region_and_option_has_a_name() {
    for kind in LayoutKind::ALL {
        assert!(!kind.key().is_empty() && !kind.title().is_empty() && !kind.summary().is_empty());
        let mut layout = Layout {
            kind,
            ..Layout::default()
        };
        let order = layout.arrangement().order().to_vec();
        assert_eq!(
            layout.arrangement_mut().order(),
            order,
            "both views of {kind:?} agree"
        );
    }
    let keys: Vec<&str> = RegionId::ALL.iter().map(|id| id.key()).collect();
    let mut unique = keys.clone();
    unique.dedup();
    assert_eq!(keys.len(), unique.len(), "region keys are distinct");
    assert!(RegionId::ALL.iter().all(|id| !id.title().is_empty()));
    let views: Vec<&str> = SidebarView::ALL.iter().map(|view| view.key()).collect();
    assert_eq!(views, ["explorer", "source_control", "agents"]);
    assert_eq!(AgentsPlacement::Column.key(), "column");
    assert_eq!(AgentsPlacement::EditorTabs.key(), "editor_tabs");
}

#[test]
fn the_second_editor_group_keeps_its_own_mode_and_cursor() {
    let mut settings = WorkspaceSettings {
        viewer_mode: ViewerMode::Staged,
        editor_cursor: 4,
        ..WorkspaceSettings::default()
    };
    let second = &mut settings.layout.workbench.groups.second;
    second.viewer_mode = ViewerMode::Unstaged;
    second.editor_cursor = 9;
    assert_eq!(
        (settings.document_mode(0), settings.document_cursor(0)),
        (ViewerMode::Staged, 4)
    );
    assert_eq!(
        (settings.document_mode(1), settings.document_cursor(1)),
        (ViewerMode::Unstaged, 9)
    );
}

#[test]
fn a_size_that_is_not_a_number_becomes_the_default() {
    let mut settings = WorkspaceSettings::default();
    settings.layout.supervisor.agents.width = f32::NAN;
    settings.layout.normalize();
    assert_eq!(
        settings.layout.supervisor.agents.width,
        RegionId::Agents.limits().default
    );
}
