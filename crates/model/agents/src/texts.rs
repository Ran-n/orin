/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 03:43:34.284026
+ Revised: 	2026/12/27 03:43:34.284026
*/

//! What this crate says on screen, in every language Orin speaks: why a session failed or refused
//! something, what each agent needs, and Orin's own words inside a conversation.
//!
//! Doesn't own: which of them is also logged, in English (`words.rs`).

pub mod accounts;
pub mod adapter;
pub mod conversation;
pub mod engines;
pub mod history;
pub mod requests;
pub mod summary;
