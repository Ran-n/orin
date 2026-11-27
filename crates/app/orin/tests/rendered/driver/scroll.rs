// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 12:38:27.735153
//+ Revised: 	2026/11/17 12:38:27.735153
// -----------------------------------------------------------------------------

//! Scrolling with the mouse wheel over part of the window.

use super::*;

impl AppDriver {
    /// Turn the wheel `notches` times (negative scrolls down) at `below` logical pixels under
    /// the control `id`.
    pub fn scroll_below(&mut self, id: &str, below: f64, notches: i32) -> Result<()> {
        let (x, y) = self.control_center(id)?;
        self.window.wheel(x, y + below, notches)
    }
}
