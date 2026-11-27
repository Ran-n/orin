// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 17:01:24.670454
//+ Revised: 	2026/11/18 17:01:24.670454
// -----------------------------------------------------------------------------

//! Unit tests of the readings and of the judgement against a limit. They run in the ordinary test
//! pass, with no window and no app: the readings are of this test process or of a process that has
//! already exited.

use std::{
    env,
    ffi::OsString,
    hint,
    process::Command,
    time::{Duration, Instant},
};

use anyhow::{Result, ensure};

use super::{elapsed_since_start, sample};
use crate::rendered::resources::budgets::{Bytes, Percent, Seconds, judge, median};

/// How long the busy loop spins: far above Windows' CPU-time accounting granularity.
const BUSY_FOR: Duration = Duration::from_millis(200);

#[test]
fn sample_reports_more_cpu_time_after_a_busy_loop() -> Result<()> {
    // Given the CPU time this test process has used so far
    let before = sample(std::process::id())?;
    // When the test spins on its own thread
    spin_for(BUSY_FOR);
    // Then the process reports more CPU time
    let after = sample(std::process::id())?;
    ensure!(
        after.cpu > before.cpu,
        "CPU time did not rise: {:?} before, {:?} after",
        before.cpu,
        after.cpu
    );
    Ok(())
}

#[test]
fn sample_reports_private_bytes_of_this_process() -> Result<()> {
    // Given this test process, which has allocated its own memory
    // When it is sampled
    let usage = sample(std::process::id())?;
    // Then its private bytes are above zero
    ensure!(
        usage.private_bytes > 0,
        "a running process reported no private bytes"
    );
    Ok(())
}

#[test]
fn sample_of_an_exited_process_is_an_error_not_zeros() -> Result<()> {
    // Given a process that has exited and been reaped
    let pid = exited_process_id()?;
    // When it is sampled
    let result = sample(pid);
    // Then the reading fails instead of reporting zeros
    ensure!(
        result.is_err(),
        "an exited process read as {:?}",
        result.ok()
    );
    Ok(())
}

#[test]
fn elapsed_since_start_of_this_process_is_a_positive_duration() -> Result<()> {
    // Given this test process, started before this test ran
    // When its time since start is read
    let elapsed = elapsed_since_start(std::process::id())?;
    // Then it is positive and under a day
    ensure!(
        elapsed > Duration::ZERO && elapsed < Duration::from_secs(86_400),
        "elapsed since start was {elapsed:?}"
    );
    Ok(())
}

#[test]
fn a_reading_over_its_limit_fails_and_names_its_budget() -> Result<()> {
    // Given a memory limit of 150 MiB
    let limit = Bytes(150 * 1024 * 1024);
    // When the reading is 184 MiB
    let error = judge("idle_memory", Bytes(184 * 1024 * 1024), limit)
        .expect_err("a reading over its limit must fail");
    // Then the error names the budget and both figures
    ensure!(
        error.to_string() == "idle_memory: measured 184.0MiB, limit 150.0MiB",
        "unexpected message: {error}"
    );
    Ok(())
}

#[test]
fn a_reading_exactly_at_its_limit_passes() -> Result<()> {
    // Given a start-up limit of 1.5 s
    let limit = Seconds(Duration::from_millis(1500));
    // When the reading is exactly 1.5 s
    // Then the reading passes
    judge("startup", limit, limit)
}

#[test]
fn half_a_second_of_cpu_over_one_second_is_fifty_percent_of_a_core() -> Result<()> {
    // Given half a second of CPU time over one second of wall time
    // When it is expressed as a share of one core
    let share = Percent::of_one_core(Duration::from_millis(500), Duration::from_secs(1));
    // Then it is fifty percent
    ensure!(share == Percent(50.0), "share was {share}");
    Ok(())
}

#[test]
fn median_of_three_runs_is_the_middle_value() -> Result<()> {
    // Given three runs in no particular order
    let mut runs = [3.0, 1.0, 2.0];
    // When the median is taken
    let middle = median(&mut runs)?;
    // Then it is the middle run
    ensure!(middle.total_cmp(&2.0).is_eq(), "median was {middle}");
    Ok(())
}

/// Spins on this thread until `duration` has passed, so the process accrues CPU time.
fn spin_for(duration: Duration) {
    let started = Instant::now();
    while started.elapsed() < duration {
        hint::spin_loop();
    }
}

/// The id of a process that has exited. Its handle is closed once the `Child` is dropped, so
/// Windows no longer reports it.
fn exited_process_id() -> Result<u32> {
    let interpreter = env::var_os("ComSpec").unwrap_or_else(|| OsString::from("cmd.exe"));
    let mut child = Command::new(interpreter).args(["/C", "exit 0"]).spawn()?;
    let pid = child.id();
    child.wait()?;
    Ok(pid)
}
