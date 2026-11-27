// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:45.950538
//+ Revised: 	2026/11/25 19:51:02.440689
// -----------------------------------------------------------------------------

//! Waiting for another process: it ends during the wait, has ended already, or outlasts the limit.

use orin_process::ended::{Waited, wait_for_end};
use std::{
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

/// Far longer than anything here should take.
const LONG: Duration = Duration::from_secs(30);

/// A process that runs for longer than any of these tests may take, until it is killed.
fn running() -> Child {
    #[cfg(windows)]
    let (program, arguments) = ("ping.exe", ["-n", "60", "127.0.0.1"].as_slice());
    #[cfg(unix)]
    let (program, arguments) = ("/bin/sleep", ["60"].as_slice());
    Command::new(program)
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap()
}

fn stop(mut child: Child) {
    child.kill().unwrap();
    child.wait().unwrap();
}

#[test]
fn integration_the_wait_returns_when_the_process_ends() {
    let child = running();
    let id = child.id();
    let started = Instant::now();
    let stopper = thread::spawn(move || {
        thread::sleep(Duration::from_millis(300));
        stop(child);
    });
    let waited = wait_for_end(id, LONG);
    let elapsed = started.elapsed();
    stopper.join().unwrap();
    assert_eq!(waited.unwrap(), Waited::Ended);
    assert!(elapsed >= Duration::from_millis(250), "{elapsed:?}");
    assert!(elapsed < LONG / 2, "{elapsed:?}");
}

#[test]
fn integration_a_process_that_is_gone_is_not_waited_for() {
    let child = running();
    let id = child.id();
    stop(child);
    let started = Instant::now();
    assert_eq!(wait_for_end(id, LONG).unwrap(), Waited::Ended);
    assert!(started.elapsed() < LONG / 2);
}

#[test]
fn regression_a_process_nobody_reaped_counts_as_ended() {
    let mut child = running();
    child.kill().unwrap();
    let waited = wait_for_end(child.id(), LONG);
    child.wait().unwrap();
    assert_eq!(waited.unwrap(), Waited::Ended);
}

#[test]
fn integration_the_wait_gives_up_at_its_limit() {
    let child = running();
    let started = Instant::now();
    let waited = wait_for_end(child.id(), Duration::from_millis(200));
    let elapsed = started.elapsed();
    stop(child);
    assert_eq!(waited.unwrap(), Waited::StillRunning);
    assert!(elapsed >= Duration::from_millis(180), "{elapsed:?}");
    assert!(elapsed < LONG / 2, "{elapsed:?}");
}

#[test]
fn unit_an_id_no_process_can_have_counts_as_ended() {
    assert_eq!(wait_for_end(u32::MAX, LONG).unwrap(), Waited::Ended);
}
