// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 16:35:06.236324
//+ Revised: 	2026/11/25 19:51:05.398786
// -----------------------------------------------------------------------------

//! Keeping a scrolled view on its line when the text size changes. A scroll offset is in pixels,
//! and everything that scrolls grows with the text, so the offset has to grow with it.

use crate::theme;
use gpui::{ScrollHandle, point};
use std::cell::Cell;

/// The text scale a scrolled view was last drawn at.
pub(crate) struct DrawnScale(Cell<f32>);

impl Default for DrawnScale {
    fn default() -> Self {
        Self::at(theme::scale())
    }
}

impl DrawnScale {
    pub(crate) fn at(scale: f32) -> Self {
        Self(Cell::new(scale))
    }

    pub(crate) fn get(&self) -> f32 {
        self.0.get()
    }

    /// Before the view is drawn: scroll to the same text when the text size changed since.
    pub(crate) fn keep_place(&self, scroll: &ScrollHandle) {
        let scale = theme::scale();
        let before = self.0.replace(scale);
        if before == scale {
            return;
        }
        let (offset, by) = (scroll.offset(), scale / before);
        scroll.set_offset(point(offset.x * by, offset.y * by));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::px;

    #[test]
    fn regression_a_new_text_size_keeps_the_place() {
        // The offset stayed in pixels while the rows grew, so other lines came on screen.
        let scroll = ScrollHandle::new();
        scroll.set_offset(point(px(-10.), px(-400.)));
        let scale = DrawnScale::at(theme::scale() / 2.);
        scale.keep_place(&scroll);
        assert_eq!(scroll.offset(), point(px(-20.), px(-800.)));
        scale.keep_place(&scroll);
        assert_eq!(scroll.offset().y, px(-800.), "once per change");
    }
}
