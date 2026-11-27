// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 13:47:19.697338
//+ Revised: 	2026/11/23 16:00:50.315262
// -----------------------------------------------------------------------------

//! Moving regions: where a dragged header lands, and stepping one place left or right.

use super::{
    moving::{RegionMove, step_order},
    resolve::Span,
};
use orin_settings::RegionId::{self, *};

fn spans(ids: &[RegionId]) -> Vec<Span> {
    ids.iter()
        .enumerate()
        .map(|(index, id)| Span {
            id: *id,
            left: index as f32 * 100.,
            width: 95.,
        })
        .collect()
}

fn dropped_at(id: RegionId, x: f32) -> Vec<RegionId> {
    let shown = [Agents, Conversation, Review];
    let mut moving = RegionMove::begin(id, &spans(&shown), 150.);
    moving.track(x);
    moving.apply(&[Agents, Conversation, Review, Terminal])
}

#[test]
fn unit_a_header_dropped_before_the_first_region_goes_first() {
    assert_eq!(
        dropped_at(Review, 0.),
        [Review, Agents, Conversation, Terminal]
    );
}

#[test]
fn unit_a_header_dropped_after_the_last_region_goes_last_among_the_shown() {
    // The hidden terminal keeps its place at the end.
    assert_eq!(
        dropped_at(Agents, 290.),
        [Conversation, Review, Agents, Terminal]
    );
}

#[test]
fn unit_a_header_dropped_onto_itself_changes_nothing() {
    assert_eq!(
        dropped_at(Conversation, 152.),
        [Agents, Conversation, Review, Terminal]
    );
    assert_eq!(
        dropped_at(Conversation, 140.),
        [Agents, Conversation, Review, Terminal]
    );
}

#[test]
fn unit_stepping_passes_the_shown_neighbour_and_stops_at_the_ends() {
    let order = [Agents, Terminal, Conversation, Review];
    let shown = [Agents, Conversation, Review];
    assert_eq!(
        step_order(&order, &shown, Agents, 1),
        [Terminal, Conversation, Agents, Review]
    );
    assert_eq!(
        step_order(&order, &shown, Review, -1),
        [Agents, Terminal, Review, Conversation],
        "the hidden terminal keeps its place"
    );
    assert_eq!(step_order(&order, &shown, Agents, -1), order);
    assert_eq!(step_order(&order, &shown, Review, 1), order);
    assert_eq!(step_order(&order, &shown, Terminal, 1), order, "not shown");
}
