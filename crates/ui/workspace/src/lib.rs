/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 00:33:48.634785
+ Revised: 	2026/12/27 11:13:54.287425
*/

//! Orin's window: the shell that builds every component, places them in the chosen layout, and
//! draws the title bar, menus, banners, status bar and the Welcome page around them. It is the one
//! crate that knows every component; `orin` only parses the command line and starts it.

mod chat_window;
mod driver;
mod event_handling;
mod launch;
mod layout;
#[cfg(target_os = "macos")]
mod mac_window;
mod menus;
mod options;
mod placement;
mod recovery_notice;
mod regions;
mod session_end;
mod shutdown;
pub mod test_window;
mod texts;
mod welcome;
mod window_opening;
mod workspace;

pub use launch::{StartFailure, run};
pub use options::LaunchOptions;

// The components and the shared base, named from the crate root as the shell named them from
// `desktop`.
pub(crate) use orin_ui_account::{orin_account, section as orin_account_section};
pub(crate) use orin_ui_agents::{agent_list, agent_tiles, agent_view, providers};
pub(crate) use orin_ui_editor::code_view;
pub(crate) use orin_ui_project::{changes, explorer};
pub(crate) use orin_ui_settings::settings_page;
pub(crate) use orin_ui_shared::actions::*;
pub(crate) use orin_ui_shared::{
    assets, avatar, controls, events, file_icons, folders, keymap, project_errors, project_model,
    sentence, shared, shell_data, theme, widgets,
};
pub(crate) use orin_ui_terminal::terminal_panel;
pub(crate) use orin_ui_update::{update_actions, update_tidy};
