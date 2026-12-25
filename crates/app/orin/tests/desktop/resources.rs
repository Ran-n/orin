/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 17:01:51.024377
+ Revised: 	2026/12/24 13:44:41.924249
*/

//! The resource budgets (`docs/design-decisions.md`, row 8) as test entries: each measures the release build named by
//! `ORIN_TEST_BINARY`, one at a time (`--test-threads=1`), and skips a debug build with a message.

use super::rendered;
use anyhow::Result;

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn idle_cpu_within_budget() -> Result<()> {
    rendered::resources::idle::idle_cpu_within_budget()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn idle_memory_within_budget() -> Result<()> {
    rendered::resources::idle::idle_memory_within_budget()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn signed_in_idle_cpu_within_budget() -> Result<()> {
    rendered::resources::signed_in::signed_in_idle_cpu_within_budget()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn signed_in_idle_memory_within_budget() -> Result<()> {
    rendered::resources::signed_in::signed_in_idle_memory_within_budget()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn startup_within_budget() -> Result<()> {
    rendered::resources::startup::startup_within_budget()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn open_rust_file_within_budget() -> Result<()> {
    rendered::resources::open_file::open_rust_file_within_budget()
}

#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn resize_beside_a_long_preview_within_budget() -> Result<()> {
    rendered::resources::resizing::resize_beside_a_long_preview_within_budget()
}

#[cfg(feature = "agent-fixture")]
#[test]
#[ignore = "requires a desktop session (on Linux a virtual one) and native rendering"]
fn streaming_agent_within_budget() -> Result<()> {
    rendered::resources::streaming::streaming_agent_within_budget()
}
