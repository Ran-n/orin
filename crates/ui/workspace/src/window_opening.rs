/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 05:58:36.040313
+ Revised: 	2026/12/02 16:35:33.540737
*/

//! How a window of Orin's opens: where (the remembered place, as far as the displays there are
//! now show it), with Orin's own caption, and whether it takes the keyboard. The main window and
//! the chat windows open alike.

use crate::{
    layout::{OWN_CAPTION, TRAFFIC_LIGHT_X, TRAFFIC_LIGHT_Y},
    placement::{Placement, display_of},
    test_window::Runner,
};
use gpui::{
    App, Bounds, DisplayId, TitlebarOptions, Window, WindowBounds, WindowOptions, point, px,
};

const APP_ID: &str = "com.breren.Orin";

/// What a window opens with: its remembered place, its first title, and who drives the run.
#[derive(Clone, Copy, Debug)]
pub struct Opening {
    pub placement: Placement,
    pub title: &'static str,
    pub runner: Runner,
}

/// Where the window opens, given the displays there are now, and on which of them.
fn window_bounds(placement: Placement, cx: &App) -> (WindowBounds, Option<DisplayId>) {
    let centred = Bounds::centered(None, placement.opening_size(), cx);
    let displays = cx.displays();
    let areas: Vec<_> = displays.iter().map(|display| display.bounds()).collect();
    let opening = placement.opening(centred, &areas);
    let display = display_of(opening.get_bounds(), &areas).map(|index| displays[index].id());
    // Windows takes a place off the primary display only with its display named; elsewhere the
    // place alone decides.
    (opening, display.filter(|_| cfg!(windows)))
}

/// Put the window where it was remembered, which GPUI misses on a display of another scale.
#[cfg(windows)]
pub fn settle(placement: Placement, window: &Window, cx: &App) {
    use crate::placement::windows::{Spot, settle};
    if let Some(corner) = placement.on_screen() {
        let size = placement.opening_size();
        let least = placement.least();
        settle(
            window,
            Spot {
                corner,
                size,
                least,
            },
            cx,
        );
    }
}

#[cfg(not(windows))]
pub fn settle(_placement: Placement, _window: &Window, _cx: &App) {}

/// Whether a window takes the keyboard: the test driver's must not take it from whoever is at
/// the machine.
pub fn takes_focus(runner: Runner) -> bool {
    runner == Runner::Person
}

pub fn window_options(opening: Opening, cx: &App) -> WindowOptions {
    let (bounds, display_id) = window_bounds(opening.placement, cx);
    WindowOptions {
        window_bounds: Some(bounds),
        display_id,
        window_min_size: Some(opening.placement.least()),
        // Orin's title bar is the caption on Windows and macOS (`layout/window_controls.rs`).
        titlebar: Some(TitlebarOptions {
            title: Some(opening.title.into()),
            appears_transparent: OWN_CAPTION,
            traffic_light_position: Some(point(px(TRAFFIC_LIGHT_X), px(TRAFFIC_LIGHT_Y))),
        }),
        app_id: Some(APP_ID.into()),
        focus: takes_focus(opening.runner),
        ..Default::default()
    }
}
