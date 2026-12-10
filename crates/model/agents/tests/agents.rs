/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 17:35:23.707470
+ Revised: 	2026/12/10 11:03:08.415652
*/

//! Agent sessions over a real subprocess speaking ACP: the offline fixture, never a vendor's CLI.

#![cfg(feature = "agent-fixture")]
#[path = "agents/commands.rs"]
mod commands;
#[path = "agents/conversation.rs"]
mod conversation;
#[path = "agents/failures.rs"]
mod failures;
#[path = "agents/images.rs"]
mod images;
#[path = "agents/lifecycle.rs"]
mod lifecycle;
#[path = "agents/mentions.rs"]
mod mentions;
#[path = "agents/options.rs"]
mod options;
#[path = "agents/permission.rs"]
mod permission;
#[path = "agents/probes.rs"]
mod probes;
#[path = "agents/reopen.rs"]
mod reopen;
#[path = "agents/spawning.rs"]
mod spawning;
#[path = "agents/support.rs"]
mod support;
#[path = "agents/switching.rs"]
mod switching;
#[path = "agents/usage.rs"]
mod usage;
