/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 15:13:22.497183
+ Revised: 	2026/12/27 03:58:21.506898
*/

//! The rendered suite's modules: a file per part of the window, plus the harness they share. The ones
//! for Windows alone are about Windows itself: its cloaking, monitors, session end and real input, and
//! the resource budgets, which were measured there.

pub mod accounts_flow;
#[cfg(feature = "agent-fixture")]
pub mod agent_flow;
pub mod assertions;
mod capture;
#[cfg(feature = "agent-fixture")]
pub mod chat_flow;
pub mod diff_flow;
pub mod documents_flow;
pub mod driver;
pub mod editor_flow;
pub mod explorer_flow;
pub(crate) mod fixture;
pub mod highlight_flow;
#[cfg(feature = "agent-fixture")]
pub mod keyboard_flow;
pub mod language_flow;
pub mod launch_flow;
pub mod layout_flow;
pub mod link_flow;
pub mod markdown_flow;
mod note;
pub mod orin_account_flow;
pub mod orin_account_live;
pub mod orin_account_profile;
pub mod orin_account_restart;
pub mod orin_account_sync;
pub mod pages;
pub mod pixels;
#[cfg(windows)]
pub mod placement_flow;
pub mod places_flow;
pub mod privacy;
pub mod project_menu_flow;
mod protocol;
pub mod quit_flow;
#[cfg(windows)]
pub mod real_flow;
#[cfg(windows)]
pub mod real_input;
#[cfg(windows)]
pub mod resources;
pub mod selection_flow;
#[cfg(windows)]
pub mod session_end_flow;
pub mod settings_flow;
pub mod snapshots;
pub mod state;
pub mod update_flow;
#[cfg(windows)]
pub mod visibility;
pub mod welcome_flow;
mod window;
pub mod workspace_flow;
