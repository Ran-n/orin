// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 01:00:25.834781
//+ Revised: 	2026/11/30 03:59:37.467526
// -----------------------------------------------------------------------------

//! Idle CPU and idle private bytes of the release app signed in to the Orin account, against the
//! stand-in service in this test process (`docs/design-decisions.md`, row 8): the same readings
//! and limits as `idle.rs`, after the start-up check has answered. Each run starts with a saved
//! sign-in: the username in the settings and the token in the test driver's credential file.
//!
//! Doesn't own: the limits (`budgets.rs`), the signed-out readings (`idle.rs`) or the release check
//! (`release.rs`).

use std::thread;

use anyhow::{Result, ensure};
use orin_account::{testing::FakeService, worker::TOKEN_KEY};
use orin_credentials::{CredentialStore, file::FileStore};
use serde_json::json;

use super::{
    budgets::{Bytes, IDLE_CPU_MARGIN, IDLE_MEMORY_LIMIT, Percent, check, median},
    idle::{MEMORY_RUNS, RUNS, SETTLE, baseline_run, idle_cpu_percent},
    release::{is_release_build, skip_debug_build},
    sample,
};
use crate::rendered::{
    driver::AppDriver,
    fixture::{CREDENTIALS, LaunchOptions},
    privacy,
};

const SIGNED_IN_CPU: &str = "signed_in_idle_cpu";
const SIGNED_IN_MEMORY: &str = "signed_in_idle_memory";
const USERNAME: &str = "orin_budget";

/// Signed in, idle, Orin costs no more CPU than the empty window plus `IDLE_CPU_MARGIN`.
pub fn signed_in_idle_cpu_within_budget() -> Result<()> {
    let baseline_binary = super::baseline::binary()?;
    let (mut baseline_runs, mut orin_runs) = (Vec::new(), Vec::new());
    for _ in 0..RUNS {
        let service = FakeService::start();
        let Some(mut app) = signed_in(&service)? else {
            return skip_debug_build(SIGNED_IN_CPU);
        };
        orin_runs.push(idle_cpu_percent(app.child_id())?.0);
        app.ensure_running()?;
        baseline_runs.push(baseline_run(&baseline_binary)?);
    }
    let baseline = median(&mut baseline_runs)?;
    let measured = median(&mut orin_runs)?;
    tracing::info!(
        ?baseline_runs,
        ?orin_runs,
        "signed-in idle CPU runs, percent of one core"
    );
    check(
        SIGNED_IN_CPU,
        Percent(measured),
        Percent(baseline + IDLE_CPU_MARGIN.0),
    )
}

/// Signed in, idle, Orin holds under `IDLE_MEMORY_LIMIT` of private bytes.
pub fn signed_in_idle_memory_within_budget() -> Result<()> {
    let mut runs = Vec::with_capacity(MEMORY_RUNS);
    for _ in 0..MEMORY_RUNS {
        let service = FakeService::start();
        let Some(mut app) = signed_in(&service)? else {
            return skip_debug_build(SIGNED_IN_MEMORY);
        };
        thread::sleep(SETTLE);
        runs.push(sample(app.child_id())?.private_bytes as f64);
        app.ensure_running()?;
    }
    tracing::info!(?runs, "signed-in idle memory runs, private bytes");
    let measured = median(&mut runs)?;
    check(SIGNED_IN_MEMORY, Bytes(measured as u64), IDLE_MEMORY_LIMIT)
}

/// A fresh app signed in to `service` with its terminal at a prompt, once the start-up check has
/// answered. `None` when the app is a debug build.
fn signed_in(service: &FakeService) -> Result<Option<AppDriver>> {
    service.add_account(USERNAME, "correct horse battery");
    let token = service.add_session(USERNAME, "Test computer");
    let scratch = privacy::scratch()?;
    std::fs::write(
        scratch.path().join("settings.json"),
        json!({"schema_version": 3, "account": {"username": USERNAME}}).to_string(),
    )?;
    FileStore::new(scratch.path().join(CREDENTIALS)).write(TOKEN_KEY, &token)?;
    let options = LaunchOptions {
        open_project: true,
        env: vec![("ORIN_ACCOUNT_SERVICE".into(), service.url().into())],
        ..LaunchOptions::default()
    };
    let mut app = AppDriver::start_in(scratch, options)?;
    if !is_release_build(&mut app)? {
        return Ok(None);
    }
    app.wait_for(
        "the start-up check answered and the preferences synced",
        |state| {
            state["orin_account"]["state"] == "signed_in"
                && state["orin_account"]["sync"] == "synced"
        },
    )?;
    // The check, then the empty account's preferences fetched and filled with this computer's.
    let routes = service.routes();
    ensure!(
        routes
            == [
                "GET /v1/account",
                "GET /v1/preferences",
                "PUT /v1/preferences"
            ],
        "the start-up requests were {routes:?}"
    );
    app.press("ctrl-`")?;
    Ok(Some(app))
}
