/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 00:33:48.070198
+ Revised: 	2026/12/27 04:04:03.577018
*/

//! The agents as components of Orin's window: the agent list and its sessions, each
//! conversation, its tool calls and panels, Mission control's tiles, and the providers on offer.

// The shared base, named from the crate root as the components named it from `desktop`.
pub(crate) use orin_ui_shared::{
    assets, controls, editor, events, file_icons, folders, markdown_view, motion, shared,
    shell_data, theme, widgets,
};

pub mod agent_details;
pub mod agent_layout;
pub mod agent_list;
pub mod agent_panels;
pub mod agent_tiles;
pub mod agent_view;
mod formats;
pub mod providers;
#[cfg(all(test, feature = "test-support"))]
mod test_session;
mod texts;
