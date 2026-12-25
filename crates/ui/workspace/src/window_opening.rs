/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 05:58:36.040313
+ Revised: 	2026/12/24 13:44:48.755463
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

#[cfg(target_os = "macos")]
use crate::test_window::is_hidden;

const APP_ID: &str = "com.breren.Orin";

/// What a window opens with: its remembered place, its first title, and who drives the run.
#[derive(Clone, Copy, Debug)]
pub struct Opening {
    pub placement: Placement,
    pub title: &'static str,
    pub runner: Runner,
}

/// Where the window opens, given the displays there are now, and on which of them.
fn window_bounds(opening: Opening, cx: &App) -> (WindowBounds, Option<DisplayId>) {
    let placement = opening.placement;
    let centred = Bounds::centered(None, placement.opening_size(), cx);
    let displays = cx.displays();
    #[cfg(target_os = "macos")]
    if is_hidden(opening.runner) {
        return (
            WindowBounds::Windowed(beside_the_screen(centred, &displays)),
            None,
        );
    }
    let areas: Vec<_> = displays.iter().map(|display| display.bounds()).collect();
    let bounds = placement.opening(centred, &areas);
    let display = display_of(bounds.get_bounds(), &areas).map(|index| displays[index].id());
    // Windows takes a place off the primary display only with its display named; elsewhere the
    // place alone decides.
    (bounds, display.filter(|_| cfg!(windows)))
}

/// Where the window of a hidden run opens on macOS, which can't cloak it: past the right edge of the
/// screen but for a sliver, since GPUI stops drawing a window none of which can be seen.
#[cfg(target_os = "macos")]
fn beside_the_screen(
    window: Bounds<gpui::Pixels>,
    displays: &[std::rc::Rc<dyn gpui::PlatformDisplay>],
) -> Bounds<gpui::Pixels> {
    const SLIVER: gpui::Pixels = px(2.);
    let edge = displays.iter().map(|display| display.bounds().right());
    let edge = edge.fold(px(0.), gpui::Pixels::max);
    Bounds::new(point(edge - SLIVER, window.origin.y), window.size)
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
    let (bounds, display_id) = window_bounds(opening, cx);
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
