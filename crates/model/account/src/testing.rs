// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:58.499532
//+ Revised: 	2026/11/29 23:27:58.499532
// -----------------------------------------------------------------------------

//! Stand-ins the account tests share with the desktop's rendered tests: a tiny HTTP server, and on
//! it a stand-in of the account service with accounts in memory and faults on request. Built only
//! for tests and with the `test-support` feature.

pub mod fake_service;
pub mod server;

pub use fake_service::{FakeService, Fault};
