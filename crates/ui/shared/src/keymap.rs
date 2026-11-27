// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 01:04:21.922173
//+ Revised: 	2026/11/24 07:49:16.806872
// -----------------------------------------------------------------------------

//! The window's keyboard shortcuts: every action a key can run, the keys it runs with (the
//! defaults, or the user's from Settings › Keyboard), and how a key is shown.
//!
//! The keys in force live in a GPUI global set by [`apply`], so every tooltip and menu that quotes
//! a shortcut reads the current one rather than a default written into its text.

mod actions;
mod bind;
mod label;
mod reserved;
#[cfg(test)]
mod tests;

pub use actions::{Group, SHORTCUTS, Shortcut, shortcut};
pub use bind::{Resolved, apply, clashes, current, keys, normalized, resolve};
pub use label::{KeyStyle, label, label_for, shortcut_text, with_keys};
pub use reserved::{EDITING_KEYS, is_editing_key};
