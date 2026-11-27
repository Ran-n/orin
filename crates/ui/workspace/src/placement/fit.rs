// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 17:09:22.686988
//+ Revised: 	2026/11/25 19:51:10.952635
// -----------------------------------------------------------------------------

//! A remembered window on the displays there are now: no larger than the one it opens on, with its
//! caption where the pointer can reach it.

use super::{MIN_HEIGHT, MIN_WIDTH, display_of};
use gpui::{Bounds, Pixels, Point, Size, point, px, size};

/// `window` as it fits on `displays`: as it is when they show all of it, else within the one it is
/// on (by its middle, or its corner), or within the first.
pub(super) fn on_displays(window: Bounds<Pixels>, displays: &[Bounds<Pixels>]) -> Bounds<Pixels> {
    let shown = |place: Point<Pixels>| displays.iter().any(|display| display.contains(&place));
    let with_corner = || {
        displays
            .iter()
            .position(|display| display.contains(&window.origin))
    };
    let index = display_of(window, displays)
        .or_else(with_corner)
        .unwrap_or(0);
    match displays.get(index) {
        Some(display) if !whole(window, shown) => {
            within(window, *display, size(px(MIN_WIDTH), px(MIN_HEIGHT)))
        }
        _ => window,
    }
}

/// Whether every corner of `window` is `shown`, as on one display or across several.
pub(super) fn whole(window: Bounds<Pixels>, shown: impl Fn(Point<Pixels>) -> bool) -> bool {
    // The last pixels inside it.
    let (right, bottom) = (window.right() - px(1.), window.bottom() - px(1.));
    let corners = [
        window.origin,
        point(right, window.top()),
        point(window.left(), bottom),
        point(right, bottom),
    ];
    corners.into_iter().all(shown)
}

/// `window` no larger than `display`, though never smaller than `least`. Where it had to shrink it
/// is moved inside; its top, which has the caption, is never above the display. It may otherwise
/// stay partly off it, where the user left it.
pub(super) fn within(
    window: Bounds<Pixels>,
    display: Bounds<Pixels>,
    least: Size<Pixels>,
) -> Bounds<Pixels> {
    let size = window.size.min(&display.size).max(&least);
    let x = if size.width < window.size.width {
        inside(window.left(), display.left(), display.right() - size.width)
    } else {
        window.left()
    };
    let y = if size.height < window.size.height {
        inside(window.top(), display.top(), display.bottom() - size.height)
    } else {
        window.top().max(display.top())
    };
    Bounds {
        origin: point(x, y),
        size,
    }
}

/// `at` between `first` and `last`, or `first` where there is no room between them.
fn inside(at: Pixels, first: Pixels, last: Pixels) -> Pixels {
    at.min(last).max(first)
}
