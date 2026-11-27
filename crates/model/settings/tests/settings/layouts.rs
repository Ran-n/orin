// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 16:03:26.625832
//+ Revised: 	2026/11/24 04:30:10.348995
// -----------------------------------------------------------------------------

//! Each layout keeps its own regions: Workbench's defaults, its options round trip, a damaged
//! order or an unknown layout falls back, and resetting touches only the chosen layout.

use super::*;

#[test]
fn a_schema_3_file_without_workbench_loads_its_defaults() {
    let json = serde_json::json!({"schema_version": 3, "layout": {"kind": "supervisor"}});
    let settings = WorkspaceSettings::from_json(json).unwrap();
    let workbench = &settings.layout.workbench;
    assert_eq!(*workbench, WorkbenchLayout::default());
    assert_eq!(workbench.order, WorkbenchLayout::REGIONS);
    assert_eq!(workbench.agents.width, 420.0);
    assert_eq!(workbench.sidebar.width, 240.0);
    assert_eq!(workbench.terminal_dock, TerminalDock::Column);
}

#[test]
fn every_workbench_option_round_trips() {
    for view in SidebarView::ALL {
        for agents_as in [AgentsPlacement::Column, AgentsPlacement::EditorTabs] {
            for dock in [TerminalDock::Bottom, TerminalDock::Column] {
                let mut settings = WorkspaceSettings::default();
                settings.layout.kind = LayoutKind::Workbench;
                let workbench = &mut settings.layout.workbench;
                (workbench.view, workbench.agents_as, workbench.terminal_dock) =
                    (view, agents_as, dock);
                workbench.move_region(RegionId::Agents, 0);
                workbench.groups.tabs[1].push(PathBuf::from("src/main.rs"));
                let json = serde_json::to_value(&settings).unwrap();
                assert_eq!(
                    WorkspaceSettings::from_json(json).unwrap(),
                    settings,
                    "{view:?} {agents_as:?} {dock:?}"
                );
            }
        }
    }
}

#[test]
fn an_incomplete_or_unknown_workbench_order_falls_back() {
    for order in [
        serde_json::json!(["editor", "agents"]),
        serde_json::json!(["sidebar", "editor", "agents", "terminal", "editor"]),
        serde_json::json!(["sidebar", "editor", "agents", "review"]),
        serde_json::json!(["sidebar", "editor", "agents", "dashboard"]),
    ] {
        let json =
            serde_json::json!({"schema_version": 3, "layout": {"workbench": {"order": order}}});
        let settings = WorkspaceSettings::from_json(json).unwrap();
        assert_eq!(
            settings.layout.workbench.order,
            WorkbenchLayout::REGIONS,
            "{order}"
        );
    }
}

#[test]
fn an_unknown_layout_opens_as_supervisor() {
    let json = serde_json::json!({"schema_version": 3, "layout": {"kind": "mission_control_v9"}});
    let settings = WorkspaceSettings::from_json(json).unwrap();
    assert_eq!(settings.layout.kind, LayoutKind::Supervisor);
}

#[test]
fn workbench_agents_have_their_own_limits() {
    let json = serde_json::json!({
        "schema_version": 3,
        "layout": {"workbench": {"agents": {"width": 2000.0, "visible": true}, "sidebar": {"width": 10.0, "visible": true}}},
    });
    let settings = WorkspaceSettings::from_json(json).unwrap();
    assert_eq!(settings.layout.workbench.agents.width, 1_000.0);
    assert_eq!(settings.layout.workbench.sidebar.width, 180.0);
    let mut unsaved = WorkspaceSettings::default();
    unsaved.layout.workbench.agents.width = 300.0;
    assert!(
        unsaved.validate().is_err(),
        "narrower than Workbench's agents minimum"
    );
}

#[test]
fn resetting_touches_only_the_chosen_layout() {
    let mut settings = WorkspaceSettings::default();
    settings.layout.supervisor.agents.width = 300.0;
    settings.layout.kind = LayoutKind::Workbench;
    settings.layout.workbench.agents_as = AgentsPlacement::EditorTabs;
    settings.layout.workbench.move_region(RegionId::Terminal, 0);
    settings.layout.reset_current();
    assert_eq!(settings.layout.workbench, WorkbenchLayout::default());
    assert_eq!(
        settings.layout.supervisor.agents.width, 300.0,
        "Supervisor keeps its sizes"
    );
    assert_eq!(
        settings.layout.kind,
        LayoutKind::Workbench,
        "the layout stays chosen"
    );
}

#[test]
fn regression_resetting_workbench_keeps_the_open_files() {
    // Resetting the sizes used to close every editor tab and the split.
    let mut settings = WorkspaceSettings::default();
    settings.layout.kind = LayoutKind::Workbench;
    settings.layout.workbench.sidebar.width = 300.0;
    let groups = &mut settings.layout.workbench.groups;
    groups.split = Some(SplitDirection::Right);
    groups.tabs = [vec![PathBuf::from("a.rs")], vec![PathBuf::from("b.rs")]];
    groups.second.selected_file = Some(PathBuf::from("b.rs"));
    groups.focused = 1;
    let open = groups.clone();
    settings.layout.reset_current();
    assert_eq!(settings.layout.workbench.groups, open);
    assert_eq!(settings.layout.workbench.sidebar.width, 240.0);
}

#[test]
fn the_arrangement_follows_the_chosen_layout() {
    let mut layout = orin_settings::Layout::default();
    assert_eq!(
        layout.arrangement().flex(OpenPanels::NONE),
        RegionId::Conversation
    );
    layout.kind = LayoutKind::Workbench;
    assert_eq!(
        layout.arrangement().flex(OpenPanels::NONE),
        RegionId::Editor
    );
    assert!(
        layout
            .arrangement()
            .is_shown(RegionId::Agents, OpenPanels::NONE)
    );
    layout.workbench.agents_as = AgentsPlacement::EditorTabs;
    assert!(
        !layout
            .arrangement()
            .is_shown(RegionId::Agents, OpenPanels::NONE),
        "conversations are editor tabs"
    );
    assert!(
        !layout
            .arrangement()
            .is_shown(RegionId::Review, OpenPanels::TERMINAL),
        "Workbench has no review"
    );
    layout
        .arrangement_mut()
        .set_terminal_dock(TerminalDock::Bottom);
    assert!(
        !layout
            .arrangement()
            .is_shown(RegionId::Terminal, OpenPanels::TERMINAL),
        "the drawer is not a column"
    );
}

#[test]
fn regression_a_layout_of_the_wrong_kind_is_refused_not_opened_as_supervisor() {
    // Only a name this version doesn't know falls back; a number is damage and is refused.
    let json = serde_json::json!({"schema_version": 3, "layout": {"kind": 5}});
    assert!(WorkspaceSettings::from_json(json).is_err());
}
