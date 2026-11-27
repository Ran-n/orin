// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 00:33:48.424108
//+ Revised: 	2026/11/18 09:50:17.210944
// -----------------------------------------------------------------------------

//! The terminal as a component of Orin's window: the shell panel, its drawn grid, and the
//! keys typed into it.

// The shared base, named from the crate root as the components named it from `desktop`.
pub(crate) use orin_ui_shared::{assets, controls, events, shared, shell_data, theme, widgets};

pub mod terminal_input;
pub mod terminal_panel;
pub mod terminal_view;
