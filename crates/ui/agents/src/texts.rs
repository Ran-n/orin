/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:04:03.759959
+ Revised: 	2026/12/27 04:04:03.759959
*/

//! What the agents say on screen, in every language Orin speaks: their conversations and message
//! box, the list and its sessions, Mission control's tiles, and Settings › Accounts.
//!
//! Doesn't own: why a session failed or refused something (`orin_agents`), or how dates and numbers
//! are written (`formats.rs`).

pub mod accounts;
pub mod changes;
pub mod conversation;
pub mod dates;
pub mod launch;
pub mod message_box;
pub mod sessions;
pub mod tiles;
pub mod tools;
