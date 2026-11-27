// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 00:33:48.285269
//+ Revised: 	2026/11/25 19:51:04.791921
// -----------------------------------------------------------------------------

//! The project as components of Orin's window: the Files tree and the Changes tab (what the
//! selected agent changed).

// The shared base, named from the crate root as the components named it from `desktop`.
pub(crate) use orin_ui_shared::{
    assets, controls, diff_view, events, file_icons, keymap, project_errors, project_model, shared,
    theme, widgets,
};

pub mod changes;
mod cursor;
pub mod explorer;
mod selection;
