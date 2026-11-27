// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:45.721206
//+ Revised: 	2026/11/18 13:04:58.208195
// -----------------------------------------------------------------------------

//! The four palettes: Orin's own dark and light (see `orin`), and Gruvbox dark and light (see `gruvbox`).

mod gruvbox;
mod orin;

pub use gruvbox::{GRUVBOX_DARK, GRUVBOX_LIGHT};
pub use orin::{DARK, LIGHT};
