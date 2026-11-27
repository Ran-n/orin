// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 13:47:19.566148
//+ Revised: 	2026/11/23 16:00:50.179591
// -----------------------------------------------------------------------------

//! Width resolution: shrink order, minimums, and hidden regions giving their width away.

use super::resolve::{Span, resolve};
use orin_settings::{
    Arrangement, DocumentsState, OpenPanels, RegionId, SupervisorLayout, TerminalDock,
};

const DIVIDER: f32 = 5.0;

fn widths(spans: &[Span]) -> Vec<(RegionId, f32)> {
    spans.iter().map(|span| (span.id, span.width)).collect()
}

#[test]
fn unit_the_conversation_takes_what_the_others_leave() {
    let layout = SupervisorLayout::default();
    let spans = resolve(&layout, OpenPanels::NONE, 1280., DIVIDER);
    assert_eq!(
        widths(&spans),
        [
            (RegionId::Agents, 236.),
            (RegionId::Conversation, 1280. - 236. - 360. - 2. * DIVIDER),
            (RegionId::Review, 360.),
        ]
    );
    assert_eq!(spans[1].left, 236. + DIVIDER);
}

#[test]
fn unit_a_narrow_window_shrinks_the_review_first_then_the_agents() {
    let mut layout = SupervisorLayout::default();
    layout.pane.review.width = 600.;
    layout.agents.width = 300.;
    // Enough to shrink the review to 400 and keep agents as they are.
    let total = 300. + 420. + 400. + 2. * DIVIDER;
    let spans = resolve(&layout, OpenPanels::NONE, total, DIVIDER);
    assert_eq!(spans[0].width, 300.);
    assert_eq!(spans[2].width, 400.);
    // Narrower: the review is at its minimum, then the agents give way.
    let total = 250. + 420. + 240. + 2. * DIVIDER;
    let spans = resolve(&layout, OpenPanels::NONE, total, DIVIDER);
    assert_eq!(widths(&spans)[0], (RegionId::Agents, 250.));
    assert_eq!(widths(&spans)[2], (RegionId::Review, 240.));
}

#[test]
fn unit_minimums_hold_at_the_smallest_window() {
    let layout = SupervisorLayout::default();
    let spans = resolve(
        &layout,
        OpenPanels::NONE,
        180. + 420. + 240. + 2. * DIVIDER,
        DIVIDER,
    );
    assert_eq!(
        widths(&spans),
        [
            (RegionId::Agents, 180.),
            (RegionId::Conversation, 420.),
            (RegionId::Review, 240.),
        ]
    );
}

#[test]
fn unit_hidden_regions_give_their_width_to_the_conversation() {
    let mut layout = SupervisorLayout::default();
    layout.agents.visible = false;
    layout.pane.review.visible = false;
    let spans = resolve(&layout, OpenPanels::NONE, 1000., DIVIDER);
    assert_eq!(widths(&spans), [(RegionId::Conversation, 1000.)]);
}

#[test]
fn unit_wide_review_replaces_the_conversation() {
    let mut layout = SupervisorLayout::default();
    layout.pane.review_wide = true;
    layout.pane.review.visible = false;
    let spans = resolve(&layout, OpenPanels::NONE, 1000., DIVIDER);
    assert_eq!(
        widths(&spans),
        [
            (RegionId::Agents, 236.),
            (RegionId::Review, 1000. - 236. - DIVIDER)
        ]
    );
}

#[test]
fn unit_the_terminal_is_a_region_only_when_docked_as_an_open_column() {
    let mut layout = SupervisorLayout::default();
    assert_eq!(
        resolve(&layout, OpenPanels::TERMINAL, 1400., DIVIDER).len(),
        4,
        "a column by default"
    );
    layout.terminal_dock = TerminalDock::Bottom;
    assert_eq!(
        resolve(&layout, OpenPanels::TERMINAL, 1400., DIVIDER).len(),
        3,
        "drawer"
    );
    layout.terminal_dock = TerminalDock::Column;
    assert_eq!(
        resolve(&layout, OpenPanels::NONE, 1400., DIVIDER).len(),
        3,
        "closed"
    );
    layout.move_region(RegionId::Terminal, 1);
    let spans = resolve(&layout, OpenPanels::TERMINAL, 1400., DIVIDER);
    assert_eq!(spans[1].id, RegionId::Terminal);
    assert_eq!(spans[1].width, 320.);
}

#[test]
fn unit_a_document_and_its_listing_fit_beside_the_conversation() {
    let layout = SupervisorLayout::default();
    let spans = resolve(&layout, OpenPanels::DOCUMENTS, 1280., DIVIDER);
    assert_eq!(
        widths(&spans),
        [
            (RegionId::Agents, 236.),
            (RegionId::Conversation, 420.),
            (RegionId::Review, 240.),
            (
                RegionId::Documents,
                1280. - 236. - 420. - 240. - 3. * DIVIDER
            ),
        ]
    );
}

#[test]
fn unit_the_smallest_window_keeps_the_listing_and_the_document_and_sets_the_agents_aside() {
    let mut layout = SupervisorLayout::default();
    let spans = resolve(&layout, OpenPanels::DOCUMENTS, 1000., DIVIDER);
    let beside = 1000. - 420. - 2. * DIVIDER;
    assert_eq!(
        widths(&spans),
        [
            (RegionId::Conversation, 420.),
            (RegionId::Review, 240.),
            // The room the agents left goes to the document, not only to the conversation.
            (RegionId::Documents, beside - 240.),
        ]
    );
    layout.prefer(Some(RegionId::Agents));
    let spans = resolve(&layout, OpenPanels::DOCUMENTS, 1000., DIVIDER);
    let ids: Vec<RegionId> = spans.iter().map(|span| span.id).collect();
    assert_eq!(
        ids,
        [RegionId::Agents, RegionId::Conversation, RegionId::Review]
    );
}

#[test]
fn unit_every_shown_region_lies_inside_the_window_with_a_document_open() {
    let terminal_too = OpenPanels {
        documents: DocumentsState::Open,
        ..OpenPanels::TERMINAL
    };
    for open in [OpenPanels::DOCUMENTS, terminal_too] {
        for total in (1000..2600).step_by(50) {
            let total = total as f32;
            let spans = resolve(&SupervisorLayout::default(), open, total, DIVIDER);
            let right = spans.last().unwrap().right();
            assert!((right - total).abs() < 0.5, "{open:?} at {total}: {right}");
        }
    }
}

#[test]
fn unit_wide_review_fills_with_the_document() {
    let mut layout = SupervisorLayout::default();
    layout.pane.toggle_wide();
    let spans = resolve(&layout, OpenPanels::DOCUMENTS, 1280., DIVIDER);
    assert_eq!(
        widths(&spans),
        [
            (RegionId::Agents, 236.),
            (RegionId::Review, 360.),
            (RegionId::Documents, 1280. - 236. - 360. - 2. * DIVIDER),
        ]
    );
}

#[test]
fn unit_the_filling_region_never_steps_aside() {
    let mut layout = SupervisorLayout::default();
    layout.pane.toggle_wide();
    layout.prefer(Some(RegionId::Agents));
    let spans = resolve(&layout, OpenPanels::DOCUMENTS, 500., DIVIDER);
    assert!(spans.iter().any(|span| span.id == RegionId::Documents));
}
