// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 00:33:48.495267
//+ Revised: 	2026/11/18 09:50:17.273928
// -----------------------------------------------------------------------------

//! Orin's own updates as a component of the window: the update banner, the checks, the download
//! and install, Settings › Updates, and tidying up after an update.

// The shared base, named from the crate root as the components named it from `desktop`.
pub(crate) use orin_ui_shared::{assets, controls, events, shared, theme, widgets};

pub mod update_actions;
pub mod update_tidy;
