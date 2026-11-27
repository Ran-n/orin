// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 20:25:18.650023
//+ Revised: 	2026/11/24 04:29:09.617951
// -----------------------------------------------------------------------------

//! Small pieces of interface drawn only from their arguments, shared by the components and the
//! shell: empty states, banners, a region's title, a setting row, the version and the page width.

mod banner;
mod empty;
mod text;

pub use banner::{banner, banner_text, error_strip};
pub use empty::{empty_hint, empty_state, primary_action};
pub use text::{header_title, page_width, setting, version_setting};
