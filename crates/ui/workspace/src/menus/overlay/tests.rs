/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 02:10:34.079025
+ Revised: 	2026/12/02 16:35:32.956498
*/

//! Where a menu opens: below its button, or rising above it, always above the status bar.

use super::{GAP, MAX_HEIGHT, Placement, WINDOW_MARGIN, placement};
use crate::{
    controls::ControlBounds,
    menus::{Menu, OpenMenu},
    theme,
};
use gpui::{Corner, ScrollHandle, point, px};

const WINDOW_HEIGHT: f32 = 800.0;
const BUTTON_HEIGHT: f32 = 24.0;

fn opened(menu: Menu, y: f32) -> OpenMenu {
    OpenMenu {
        menu,
        anchor: ControlBounds {
            id: "button".to_owned(),
            x: 100.0,
            y,
            width: 80.0,
            height: BUTTON_HEIGHT,
            enabled: true,
            clipped_x: false,
        },
        host: Default::default(),
        controls: Default::default(),
        previous: None,
        query: String::new(),
        highlighted: None,
        scroll: ScrollHandle::new(),
    }
}

fn floor() -> f32 {
    WINDOW_HEIGHT - theme::metric(theme::STATUS_BAR_HEIGHT) - WINDOW_MARGIN
}

#[test]
fn a_menu_near_the_top_hangs_below_its_button_with_full_height() {
    let Placement {
        corner,
        position,
        room,
    } = placement(&opened(Menu::Project, 40.0), WINDOW_HEIGHT);
    let top = 40.0 + BUTTON_HEIGHT + GAP;
    assert_eq!(corner, Corner::TopLeft);
    assert_eq!(position, point(px(100.0), px(top)));
    assert!((room - (floor() - top)).abs() < f32::EPSILON);
    assert!(room > theme::metric(MAX_HEIGHT));
}

#[test]
fn a_menu_near_the_foot_rises_above_its_button() {
    let y = 700.0;
    let Placement {
        corner,
        position,
        room,
    } = placement(&opened(Menu::Project, y), WINDOW_HEIGHT);
    assert_eq!(corner, Corner::BottomLeft);
    assert_eq!(position, point(px(100.0), px(y - GAP)));
    assert!((room - (y - GAP - WINDOW_MARGIN)).abs() < f32::EPSILON);
}

#[test]
fn a_menu_below_its_button_never_reaches_the_status_bar() {
    // Too little room under the button for a full menu, and even less above it.
    let y = 250.0;
    let Placement { corner, room, .. } = placement(&opened(Menu::Project, y), 640.0);
    let top = y + BUTTON_HEIGHT + GAP;
    let floor = 640.0 - theme::metric(theme::STATUS_BAR_HEIGHT) - WINDOW_MARGIN;
    assert_eq!(corner, Corner::TopLeft);
    assert!(room < theme::metric(MAX_HEIGHT));
    assert!(top + room <= floor + f32::EPSILON);
}

#[test]
fn a_right_hand_menu_hangs_from_its_buttons_right_end() {
    let Placement {
        corner, position, ..
    } = placement(&opened(Menu::Account, 40.0), WINDOW_HEIGHT);
    assert_eq!(corner, Corner::TopRight);
    assert_eq!(position.x, px(180.0));
    let Placement { corner, .. } = placement(&opened(Menu::Account, 700.0), WINDOW_HEIGHT);
    assert_eq!(corner, Corner::BottomRight);
}

#[test]
fn a_window_too_short_for_any_menu_leaves_no_negative_room() {
    let Placement { room, .. } = placement(&opened(Menu::Project, 10.0), 20.0);
    assert!(room >= 0.0);
}
