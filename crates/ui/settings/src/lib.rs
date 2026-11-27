// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 00:33:48.354100
//+ Revised: 	2026/11/24 11:25:47.215973
// -----------------------------------------------------------------------------

//! The Settings page as a component of Orin's window: its navigation, Appearance, Layout and
//! About; Accounts and Updates are views the agents and the update checks give it.

// The shared base, named from the crate root as the components named it from `desktop`.
pub(crate) use orin_ui_shared::actions::*;
pub(crate) use orin_ui_shared::{
    assets, controls, editor, folders, keymap, shared, theme, widgets,
};

pub mod settings_page;
