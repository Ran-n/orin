/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/12 22:43:37.274084
+ Revised: 	2026/12/27 03:49:35.000894
*/

//! Self-updating: which build this is, finding newer releases, and installing them.
//!
//! GPUI-free, so every rule here is testable without a window.

#[cfg(any(test, feature = "test-support"))]
pub mod testing;

pub mod bundle;
pub mod cancel;
pub mod check;
pub mod download;
pub mod error;
pub mod install;
pub mod registration;
pub mod release;
pub mod signature;
pub mod source;
pub mod target;
mod texts;
