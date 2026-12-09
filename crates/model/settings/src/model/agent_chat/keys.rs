/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.232480
+ Revised: 	2026/12/02 16:35:20.232480
*/

//! The message box's keys (Settings › Agents): which one sends, and whether Escape stops the agent.

use serde::{Deserialize, Serialize};

/// The key that sends what is written in the message box.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SendKey {
    /// Enter sends; Shift+Enter adds a line.
    #[default]
    Enter,
    /// Ctrl+Enter (Cmd+Enter on macOS) sends; Enter and Shift+Enter add a line.
    CtrlEnter,
}

/// What happens to the project's open documents before a message goes.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BeforeSend {
    /// Each one with unsaved edits is saved first, so the agent reads what is on screen.
    #[default]
    SaveFiles,
    /// Nothing is saved: the message goes at once.
    SendAtOnce,
}

/// What Escape in the message box does while the agent works.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EscapeKey {
    /// It stops the agent, as Stop does, or declines the request it waits on; menus close first.
    #[default]
    Stops,
    /// It only closes menus.
    ClosesMenus,
}
