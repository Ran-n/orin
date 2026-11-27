// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 00:33:48.776529
//+ Revised: 	2026/11/24 07:51:19.253542
// -----------------------------------------------------------------------------

//! Resizing at a divider: beside the filling region the other one takes room from it, and
//! between two others the width they share moves from one to the other, so the divider follows
//! the pointer.

use super::{
    resizing::{Divider, DividerPress, RegionDrag},
    resolve::resolve,
};
use orin_settings::{Layout, OpenPanels, RegionId, SupervisorLayout};

const OPEN: OpenPanels = OpenPanels::DOCUMENTS;

/// The drag a press on `left`'s right edge starts at `x`, in a window `total` wide.
fn press(left: RegionId, right: RegionId, total: f32) -> Option<RegionDrag> {
    let layout = SupervisorLayout::default();
    let spans = resolve(&layout, OPEN, total, 5.);
    let press = DividerPress {
        divider: Divider { left, right },
        x: 500.,
    };
    RegionDrag::begin_width(press, &spans, &layout, OPEN)
}

#[test]
fn unit_the_listing_and_the_documents_share_out_their_width() {
    let drag = press(RegionId::Review, RegionId::Documents, 1800.).unwrap();
    let mut layout = Layout::default();
    let size = drag.size_at(560., 0.);
    assert_eq!(size, 420., "the listing is 60 px wider");
    drag.apply(&mut layout, size);
    let pane = layout.supervisor.pane;
    assert_eq!((pane.review.width, pane.documents.width), (420., 420.));
    assert_eq!(drag.current(&layout), Some(420.));
}

#[test]
fn unit_neither_neighbour_leaves_its_limits() {
    let drag = press(RegionId::Review, RegionId::Documents, 1800.).unwrap();
    let shared = 360. + 480.;
    let least = RegionId::Review.limits().min;
    assert_eq!(drag.size_at(-2_000., 0.), least);
    let most = shared - RegionId::Documents.limits().min;
    assert_eq!(drag.size_at(5_000., 0.), most);
}

#[test]
fn unit_the_shared_edge_drags_even_when_the_window_is_full() {
    // At 1280 px the conversation has nothing to give; the two beside it still trade width.
    let drag = press(RegionId::Review, RegionId::Documents, 1280.).unwrap();
    assert!(drag.size_at(540., 0.) > drag.size_at(500., 0.));
}

#[test]
fn unit_beside_the_conversation_the_room_comes_from_it() {
    let drag = press(RegionId::Conversation, RegionId::Review, 1800.).unwrap();
    assert_eq!(
        drag.size_at(460., 0.),
        400.,
        "dragged left, the review grows"
    );
    let mut layout = Layout::default();
    drag.apply(&mut layout, 400.);
    let pane = layout.supervisor.pane;
    assert_eq!((pane.review.width, pane.documents.width), (400., 480.));
    let agents = press(RegionId::Agents, RegionId::Conversation, 1800.).unwrap();
    assert_eq!(agents.size_at(520., 0.), 256., "dragged right, they grow");
}

#[test]
fn unit_only_the_dragged_divider_is_highlighted() {
    let divider = |left, right| Divider { left, right };
    let drag = press(RegionId::Review, RegionId::Documents, 1800.).unwrap();
    assert!(drag.moves(divider(RegionId::Review, RegionId::Documents)));
    assert!(!drag.moves(divider(RegionId::Conversation, RegionId::Review)));
    let drawer = RegionDrag::begin_drawer(400., 240., 800.);
    assert!(!drawer.moves(divider(RegionId::Review, RegionId::Documents)));
}

#[test]
fn regression_a_region_between_two_dividers_highlights_only_the_dragged_one() {
    let divider = |left, right| Divider { left, right };
    let drag = press(RegionId::Conversation, RegionId::Review, 1800.).unwrap();
    assert!(drag.moves(divider(RegionId::Conversation, RegionId::Review)));
    assert!(!drag.moves(divider(RegionId::Review, RegionId::Documents)));
}

#[test]
fn regression_a_drawer_taller_than_the_window_allows_drags_from_where_it_is() {
    let drag = RegionDrag::begin_drawer(400., 900., 800.);
    let tallest = drag.size_at(0., 0.);
    assert_eq!(drag.size_at(0., 400.), tallest, "drawn at its tallest");
    assert_eq!(drag.size_at(0., 410.), tallest - 10., "and follows at once");
}

#[test]
fn unit_a_divider_beside_a_region_that_is_not_shown_resizes_nothing() {
    assert!(press(RegionId::Documents, RegionId::Terminal, 1800.).is_none());
}
