/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 05:58:31.810148
+ Revised: 	2026/12/02 16:35:26.106286
*/

//! Where a window other than the main one was last: a chat window's size and place, kept as the
//! main window's are (its size and place while windowed, and whether it was maximized).

use serde::{Deserialize, Serialize};

/// A chat window's size the first time it opens, in logical pixels.
const CHAT_WIDTH: f32 = 720.0;
const CHAT_HEIGHT: f32 = 800.0;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct WindowPlace {
    pub width: f32,
    pub height: f32,
    pub position: Option<(f32, f32)>,
    /// The scale of the display `position` is on, since each display counts in its own.
    pub position_scale: Option<f32>,
    /// Open maximized; the size and place are those it returns to.
    pub maximized: bool,
}

impl Default for WindowPlace {
    /// A chat window's first place: 720 × 800, where the system puts a new window.
    fn default() -> Self {
        Self {
            width: CHAT_WIDTH,
            height: CHAT_HEIGHT,
            position: None,
            position_scale: None,
            maximized: false,
        }
    }
}

impl WindowPlace {
    /// Only sizes and places Orin could have written: finite, a size above zero and a scale too.
    pub fn is_valid(&self) -> bool {
        let sized = [self.width, self.height]
            .iter()
            .all(|length| length.is_finite() && *length > 0.0);
        let placed = self
            .position
            .is_none_or(|(x, y)| x.is_finite() && y.is_finite());
        let scaled = self
            .position_scale
            .is_none_or(|scale| scale.is_finite() && scale > 0.0);
        sized && placed && scaled
    }
}
