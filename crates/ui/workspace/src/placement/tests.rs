// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 13:11:27.747810
//+ Revised: 	2026/11/25 19:51:11.009497
// -----------------------------------------------------------------------------

//! What is remembered of the window, where it opens, and on which display.

use super::{MIN_HEIGHT, MIN_WIDTH, Placement, Shown, Visibility};
use gpui::{Bounds, Pixels, WindowBounds, point, px, size};
use orin_settings::WorkspaceSettings;

fn bounds(x: f32, y: f32, width: f32, height: f32) -> Bounds<Pixels> {
    Bounds::new(point(px(x), px(y)), size(px(width), px(height)))
}

fn display() -> Bounds<Pixels> {
    bounds(0., 0., 1920., 1080.)
}

fn windowed() -> Placement {
    Placement {
        width: 1200.,
        height: 800.,
        position: Some((100., 50.)),
        scale: Some(1.),
        maximized: false,
    }
}

/// A window shown at `bounds`, at 100%.
fn shown(bounds: WindowBounds, visibility: Visibility) -> Shown {
    Shown {
        bounds,
        visibility,
        scale: 1.,
    }
}

fn maximized() -> Placement {
    let restored = WindowBounds::Maximized(bounds(100., 50., 1200., 800.));
    windowed().after(shown(restored, Visibility::Shown))
}

#[test]
fn regression_a_maximized_window_opens_maximized_over_its_restored_size() {
    let mut settings = WorkspaceSettings::default();
    maximized().store(&mut settings);
    assert!(settings.maximized);
    let opening = Placement::of(&settings).opening(display(), &[display()]);
    let restored = bounds(100., 50., 1200., 800.);
    assert_eq!(opening, WindowBounds::Maximized(restored));
}

#[test]
fn unit_a_restored_window_is_no_longer_maximized() {
    let moved = WindowBounds::Windowed(bounds(10., 20., 1300., 900.));
    let after = maximized().after(shown(moved, Visibility::Shown));
    assert_eq!(after.opening(display(), &[display()]), moved);
}

#[test]
fn unit_minimizing_a_maximized_window_forgets_nothing() {
    let minimized = WindowBounds::Windowed(bounds(100., 50., 1200., 800.));
    let after = maximized().after(shown(minimized, Visibility::Minimized));
    assert_eq!(after, maximized());
}

#[test]
fn unit_full_screen_keeps_what_it_returns_to() {
    let full = WindowBounds::Fullscreen(bounds(100., 50., 1200., 800.));
    assert_eq!(
        maximized().after(shown(full, Visibility::Shown)),
        maximized()
    );
    assert_eq!(windowed().after(shown(full, Visibility::Shown)), windowed());
}

#[test]
fn unit_a_place_no_display_shows_is_centred_instead() {
    let centred = bounds(360., 140., 1200., 800.);
    let away = Placement {
        position: Some((4000., 50.)),
        ..windowed()
    };
    let opening = away.opening(centred, &[display()]);
    assert_eq!(opening, WindowBounds::Windowed(centred));
    let second = bounds(1920., 0., 2560., 1440.);
    let opening = away.opening(centred, &[display(), second]);
    assert_eq!(opening.get_bounds().origin, point(px(4000.), px(50.)));
}

#[test]
fn regression_a_window_larger_than_its_display_opens_with_its_caption_on_screen() {
    // Saved on a large monitor and opened on a laptop alone, it was centred: its caption was above
    // the screen, where it can't be dragged or closed.
    let laptop = bounds(0., 0., 1366., 768.);
    let large = Placement {
        width: 2560.,
        height: 1400.,
        position: Some((2000., 50.)),
        ..windowed()
    };
    let centred = bounds(-597., -316., 2560., 1400.);
    let opening = large.opening(centred, &[laptop]).get_bounds();
    assert_eq!(opening, laptop);
}

#[test]
fn regression_a_window_wider_than_its_display_opens_within_it() {
    let laptop = bounds(0., 0., 1366., 768.);
    let wide = Placement {
        width: 2560.,
        position: Some((0., 0.)),
        ..windowed()
    };
    let opening = wide.opening(laptop, &[laptop]).get_bounds();
    assert_eq!(opening, laptop);
}

#[test]
fn unit_a_window_across_two_displays_stays_as_it_was() {
    let second = bounds(1920., 0., 1920., 1080.);
    let across = Placement {
        width: 3000.,
        position: Some((400., 50.)),
        ..windowed()
    };
    let opening = across.opening(display(), &[display(), second]).get_bounds();
    assert_eq!(opening, bounds(400., 50., 3000., 800.));
}

#[test]
fn unit_a_window_partly_off_its_display_stays_where_it_was_left() {
    let off = Placement {
        position: Some((1000., 500.)),
        ..windowed()
    };
    let opening = off.opening(display(), &[display()]).get_bounds();
    assert_eq!(opening, bounds(1000., 500., 1200., 800.));
}

#[test]
fn unit_a_size_too_small_is_raised_to_the_least_that_fits() {
    let tiny = Placement {
        width: 10.,
        height: 10.,
        ..windowed()
    };
    let least = size(px(MIN_WIDTH), px(MIN_HEIGHT));
    assert_eq!(tiny.opening_size(), least);
}

#[test]
fn unit_the_place_on_the_screen_counts_in_the_scale_it_was_saved_at() {
    let mut settings = WorkspaceSettings {
        position: Some((-2400., 80.)),
        ..WorkspaceSettings::default()
    };
    assert_eq!(Placement::of(&settings).on_screen(), None, "an older file");
    settings.position_scale = Some(1.25);
    let placement = Placement::of(&settings);
    assert_eq!(placement.on_screen(), Some((-3000, 100)));
    settings.position = None;
    assert_eq!(Placement::of(&settings).on_screen(), None);
}

#[test]
fn unit_the_scale_is_remembered_with_the_place() {
    let moved = Shown {
        bounds: WindowBounds::Windowed(bounds(10., 20., 1300., 900.)),
        visibility: Visibility::Shown,
        scale: 1.75,
    };
    let mut settings = WorkspaceSettings::default();
    windowed().after(moved).store(&mut settings);
    assert_eq!(settings.position_scale, Some(1.75));
    let minimized = Shown {
        visibility: Visibility::Minimized,
        scale: 1.,
        ..moved
    };
    Placement::of(&settings)
        .after(minimized)
        .store(&mut settings);
    assert_eq!(settings.position_scale, Some(1.75), "with the place kept");
}

#[test]
fn unit_the_display_of_a_window_is_the_one_with_its_middle() {
    let second = bounds(-2560., 0., 2560., 1440.);
    let across = bounds(-300., 50., 1200., 800.);
    let displays = [second, display()];
    assert_eq!(super::display_of(across, &displays), Some(1));
    let left = bounds(-2000., 50., 1200., 800.);
    assert_eq!(super::display_of(left, &displays), Some(0));
    let away = bounds(9000., 50., 1200., 800.);
    assert_eq!(super::display_of(away, &displays), None);
}
