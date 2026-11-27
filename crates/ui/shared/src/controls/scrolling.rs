// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 04:28:10.229011
//+ Revised: 	2026/11/24 07:49:04.167894
// -----------------------------------------------------------------------------

//! Scrolling an area from the keyboard: Up and Down a line, Page Up and Page Down a page, Home and
//! End to the ends. Only a plain key scrolls, since a shortcut may own a modified one.

use gpui::Modifiers;

/// One step of keyboard scrolling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scroll {
    Up,
    Down,
    PageUp,
    PageDown,
    Start,
    End,
}

/// The scroll a key asks for, when it asks for one.
pub fn scroll_for(key: &str, modifiers: Modifiers) -> Option<Scroll> {
    if modifiers.modified() {
        return None;
    }
    Some(match key {
        "up" => Scroll::Up,
        "down" => Scroll::Down,
        "pageup" => Scroll::PageUp,
        "pagedown" => Scroll::PageDown,
        "home" => Scroll::Start,
        "end" => Scroll::End,
        _ => return None,
    })
}

/// The size of a scrolling area: a row and a page, in pixels, and how far its content runs past
/// the area's height (`max`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Extent {
    pub line: f32,
    pub page: f32,
    pub max: f32,
}

/// The downward offset after `step`, from `offset`, never past either end of `extent`.
pub fn moved(step: Scroll, offset: f32, extent: Extent) -> f32 {
    let next = match step {
        Scroll::Up => offset - extent.line,
        Scroll::Down => offset + extent.line,
        Scroll::PageUp => offset - extent.page,
        Scroll::PageDown => offset + extent.page,
        Scroll::Start => 0.,
        Scroll::End => extent.max,
    };
    next.clamp(0., extent.max.max(0.))
}

#[cfg(test)]
mod tests {
    use super::{Extent, Scroll, moved, scroll_for};
    use gpui::Modifiers;

    const SHORT: Extent = Extent {
        line: 19.,
        page: 300.,
        max: 1000.,
    };

    #[test]
    fn unit_only_plain_navigation_keys_scroll() {
        assert_eq!(
            scroll_for("pagedown", Modifiers::none()),
            Some(Scroll::PageDown)
        );
        assert_eq!(scroll_for("home", Modifiers::none()), Some(Scroll::Start));
        assert_eq!(scroll_for("down", Modifiers::control()), None);
        assert_eq!(scroll_for("enter", Modifiers::none()), None);
    }

    #[test]
    fn unit_a_step_stays_between_the_two_ends() {
        assert_eq!(moved(Scroll::Up, 0., SHORT), 0.);
        assert_eq!(moved(Scroll::PageDown, 900., SHORT), 1000.);
        assert_eq!(moved(Scroll::Down, 0., SHORT), 19.);
        assert_eq!(moved(Scroll::End, 10., SHORT), 1000.);
        assert_eq!(moved(Scroll::Start, 500., SHORT), 0.);
        let nothing = Extent { max: 0., ..SHORT };
        assert_eq!(
            moved(Scroll::PageDown, 0., nothing),
            0.,
            "nothing to scroll"
        );
    }
}
