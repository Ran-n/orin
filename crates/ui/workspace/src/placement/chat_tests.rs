/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 05:58:36.726415
+ Revised: 	2026/12/02 16:35:33.073360
*/

//! Where a chat window opens: 720 × 800 the first time, then where the last one was left, apart
//! from the main window's place.

use super::{
    Placement, Shown, Visibility,
    tests::{bounds, display},
};
use gpui::{WindowBounds, px, size};
use orin_settings::WorkspaceSettings;

#[test]
fn unit_a_chat_window_opens_at_720_by_800_then_where_it_was_left() {
    let mut settings = WorkspaceSettings::default();
    let first = Placement::of_chat(&settings);
    assert_eq!(first.opening_size(), size(px(720.), px(800.)));
    let moved = Shown {
        bounds: WindowBounds::Windowed(bounds(300., 120., 760., 840.)),
        visibility: Visibility::Shown,
        scale: 1.,
    };
    first.after(moved).store_chat(&mut settings);
    let again = Placement::of_chat(&settings);
    assert_eq!(again.opening_size(), size(px(760.), px(840.)));
    let opening = again.opening(display(), &[display()]).get_bounds();
    assert_eq!(opening, bounds(300., 120., 760., 840.));
    assert_eq!(
        Placement::of(&settings),
        Placement::of(&WorkspaceSettings::default()),
        "the main window keeps its own place"
    );
}

#[test]
fn unit_a_chat_window_may_be_smaller_than_the_main_one_but_not_tiny() {
    let mut settings = WorkspaceSettings::default();
    let tiny = Shown {
        bounds: WindowBounds::Windowed(bounds(0., 0., 10., 10.)),
        visibility: Visibility::Shown,
        scale: 1.,
    };
    Placement::of_chat(&settings)
        .after(tiny)
        .store_chat(&mut settings);
    let least = size(px(super::CHAT_MIN_WIDTH), px(super::CHAT_MIN_HEIGHT));
    assert_eq!(Placement::of_chat(&settings).opening_size(), least);
}
