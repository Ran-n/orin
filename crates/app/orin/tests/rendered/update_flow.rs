/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/12 22:43:38.949009
+ Revised: 	2026/12/24 13:44:45.087221
*/

//! The updater in the real window: the check, the banner, Settings › Updates, and the
//! download-verify-restart path, against a local release server (never the network).

use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, bail, ensure};
use orin_update::signature;
use serde_json::{Value, json};

use super::{driver::AppDriver, fixture::LaunchOptions, pixels, snapshots};
#[cfg(windows)]
use orin_update::testing::registry::Installed;
use orin_update::testing::release_server::{FixtureServer, Reply};

mod release;
pub use release::*;
mod checks;
pub use checks::*;
mod install;
pub use install::*;
mod restart;
use restart::*;
mod refusals;
pub use refusals::*;
mod interruptions;
pub use interruptions::*;

const TARGET: &str = if cfg!(windows) {
    "windows-x86_64"
} else if cfg!(target_os = "macos") {
    "macos-aarch64"
} else {
    "linux-x86_64"
};

/// The key the fixture releases are signed with; the app is told its public half.
const RELEASE_SECRET: &str = "1111111111111111111111111111111111111111111111111111111111111111";

/// Somebody else's key: what a release from a taken-over forge would be signed with.
const STRANGER_SECRET: &str = "2222222222222222222222222222222222222222222222222222222222222222";
