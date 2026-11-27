// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 17:35:23.707470
//+ Revised: 	2026/11/24 07:47:37.706480
// -----------------------------------------------------------------------------

//! Agent sessions over a real subprocess speaking ACP: the offline fixture, never a vendor's CLI.

#![cfg(feature = "agent-fixture")]
#[path = "agents/conversation.rs"]
mod conversation;
#[path = "agents/failures.rs"]
mod failures;
#[path = "agents/lifecycle.rs"]
mod lifecycle;
#[path = "agents/options.rs"]
mod options;
#[path = "agents/permission.rs"]
mod permission;
#[path = "agents/spawning.rs"]
mod spawning;
#[path = "agents/support.rs"]
mod support;
