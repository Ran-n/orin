// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 13:03:18.410057
//+ Revised: 	2026/11/23 16:00:47.966537
// -----------------------------------------------------------------------------

//! Region sizes and order that are refused on save, or clamped and restored on load.

use super::super::*;

#[test]
fn region_sizes_out_of_range_are_refused_on_save() {
    for id in [
        RegionId::Agents,
        RegionId::Review,
        RegionId::Documents,
        RegionId::Terminal,
    ] {
        let limits = id.limits();
        for width in [limits.min - 1.0, limits.max + 1.0, f32::NAN, f32::INFINITY] {
            let mut settings = WorkspaceSettings::default();
            settings.layout.supervisor.region_mut(id).unwrap().width = width;
            assert!(
                matches!(settings.validate(), Err(SettingsError::Invalid("layout"))),
                "{id:?} {width}"
            );
        }
    }
    let mut settings = WorkspaceSettings::default();
    settings.layout.terminal_height = 1.0;
    assert!(settings.validate().is_err());
}

#[test]
fn region_sizes_out_of_range_are_clamped_on_load() {
    let json = serde_json::json!({
        "schema_version": 3,
        "layout": {
            "terminal_height": 5.0,
            "supervisor": {
                "agents": {"width": 1.0, "visible": true},
                "review": {"width": 1.0e9, "visible": false},
            },
        },
    });
    let settings = WorkspaceSettings::from_json(json).unwrap();
    let supervisor = &settings.layout.supervisor;
    assert_eq!(supervisor.agents.width, RegionId::Agents.limits().min);
    assert_eq!(supervisor.pane.review.width, RegionId::Review.limits().max);
    assert!(!supervisor.pane.review.visible);
    assert_eq!(settings.layout.terminal_height, MIN_TERMINAL_HEIGHT);
}

#[test]
fn a_damaged_region_order_falls_back_to_the_default() {
    let json = serde_json::json!({
        "schema_version": 3,
        "layout": {"supervisor": {"order": ["review", "review", "agents"]}},
    });
    let settings = WorkspaceSettings::from_json(json).unwrap();
    assert_eq!(settings.layout.supervisor.order, SupervisorLayout::REGIONS);
    let mut unsaved = WorkspaceSettings::default();
    unsaved.layout.supervisor.order.pop();
    assert!(matches!(
        unsaved.validate(),
        Err(SettingsError::Invalid("layout"))
    ));
    let unknown = serde_json::json!({
        "schema_version": 3,
        "layout": {"supervisor": {"order": ["agents", "sidebar"]}},
    });
    let settings = WorkspaceSettings::from_json(unknown).unwrap();
    assert_eq!(settings.layout.supervisor.order, SupervisorLayout::REGIONS);
}
