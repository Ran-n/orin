// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 16:03:25.716364
//+ Revised: 	2026/11/24 07:51:46.080061
// -----------------------------------------------------------------------------

//! Workbench's widths: its defaults, the terminal and then the sidebar view stepping aside on a
//! small window (and coming back when it grows), then the agents narrowing to their minimum;
//! right after a view is asked for, the agents step aside for it instead.

use super::resolve::{Room, Span, resolve};
use orin_settings::{AgentsPlacement, Arrangement, OpenPanels, RegionId, WorkbenchLayout};

const DIVIDER: f32 = 5.0;

fn widths(spans: &[Span]) -> Vec<(RegionId, f32)> {
    spans.iter().map(|span| (span.id, span.width)).collect()
}

#[test]
fn unit_the_editor_takes_what_the_others_leave() {
    let layout = WorkbenchLayout::default();
    let total = 1600.;
    let spans = resolve(&layout, OpenPanels::TERMINAL, total, DIVIDER);
    let editor = total - 240. - 420. - 280. - 3. * DIVIDER;
    assert_eq!(
        widths(&spans),
        [
            (RegionId::Sidebar, 240.),
            (RegionId::Editor, editor),
            (RegionId::Agents, 420.),
            (RegionId::Terminal, 280.)
        ]
    );
}

#[test]
fn unit_a_small_window_hides_the_terminal_then_the_sidebar_view() {
    let layout = WorkbenchLayout::default();
    // At 1000 px the terminal column goes first, then the sidebar view.
    let spans = resolve(&layout, OpenPanels::TERMINAL, 1000., DIVIDER);
    assert_eq!(
        widths(&spans),
        [
            (RegionId::Editor, 1000. - 420. - DIVIDER),
            (RegionId::Agents, 420.)
        ]
    );
    // Wide enough for the sidebar again, not yet for the terminal.
    let spans = resolve(
        &layout,
        OpenPanels::TERMINAL,
        240. + 360. + 420. + 2. * DIVIDER,
        DIVIDER,
    );
    let ids: Vec<RegionId> = spans.iter().map(|span| span.id).collect();
    assert_eq!(ids, [RegionId::Sidebar, RegionId::Editor, RegionId::Agents]);
    assert_eq!(spans[1].width, 360., "the editor keeps its minimum");
}

#[test]
fn unit_a_view_asked_for_on_a_small_window_sets_the_agents_aside() {
    let layout = WorkbenchLayout {
        prefer_sidebar: true,
        ..WorkbenchLayout::default()
    };
    let spans = resolve(&layout, OpenPanels::TERMINAL, 1000., DIVIDER);
    assert_eq!(
        widths(&spans),
        [
            (RegionId::Sidebar, 240.),
            (RegionId::Editor, 1000. - 240. - DIVIDER)
        ]
    );
}

#[test]
fn unit_then_the_agents_narrow_to_their_minimum() {
    let layout = WorkbenchLayout::default();
    let spans = resolve(&layout, OpenPanels::NONE, 700., DIVIDER);
    assert_eq!(
        widths(&spans),
        [
            (RegionId::Editor, 360.),
            (RegionId::Agents, 700. - 360. - DIVIDER)
        ]
    );
    let spans = resolve(&layout, OpenPanels::NONE, 600., DIVIDER);
    assert_eq!(
        spans[1].width, 320.,
        "no narrower than Workbench's agents minimum"
    );
}

#[test]
fn unit_conversations_as_editor_tabs_leave_no_agents_column() {
    let mut layout = WorkbenchLayout {
        agents_as: AgentsPlacement::EditorTabs,
        ..WorkbenchLayout::default()
    };
    let spans = resolve(&layout, OpenPanels::NONE, 1400., DIVIDER);
    assert_eq!(
        widths(&spans),
        [
            (RegionId::Sidebar, 240.),
            (RegionId::Editor, 1400. - 240. - DIVIDER)
        ]
    );
    layout.move_region(RegionId::Sidebar, 3);
    let spans = resolve(&layout, OpenPanels::NONE, 1400., DIVIDER);
    assert_eq!(
        spans.last().map(|span| span.id),
        Some(RegionId::Sidebar),
        "the sidebar moved to the right"
    );
}

#[test]
fn regression_the_asked_for_terminal_is_the_last_to_step_aside() {
    let layout = WorkbenchLayout::default();
    let shown = |asked, total| {
        let room = Room {
            layout: &layout,
            open: OpenPanels::TERMINAL,
            asked,
            total,
            divider: DIVIDER,
        };
        let spans = room.spans();
        spans.iter().any(|span| span.id == RegionId::Terminal)
    };
    assert!(!shown(None, 1000.), "nobody asked");
    assert!(shown(Some(RegionId::Terminal), 1000.));
    assert!(!shown(Some(RegionId::Terminal), 500.), "no room at all");
}
