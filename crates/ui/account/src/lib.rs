/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 23:28:00.478123
+ Revised: 	2026/12/27 04:09:24.651065
*/

//! The optional Orin account as a component of the window: [`OrinAccount`], the sign-in's state
//! and the thread its requests run on, and [`OrinAccountSection`], its card in Settings ›
//! Accounts. The Accounts menu, which the shell draws, reads the state.

// The shared base, named from the crate root as the other components name it.
pub(crate) use orin_ui_shared::{
    actions, assets, avatar, controls, editor, events, folders, shared, theme, widgets,
};

pub mod orin_account;
pub mod section;
mod texts;

pub use orin_account::{AccountService, AccountThread, OrinAccount};
pub use section::OrinAccountSection;
