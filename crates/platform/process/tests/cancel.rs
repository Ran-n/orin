// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:57:15.653893
//+ Revised: 	2026/11/25 19:51:02.328324
// -----------------------------------------------------------------------------

//! A captured command ends when the work it belongs to is cancelled, as when Orin quits while a
//! pool job waits for Git or an agent's CLI.

use orin_process::{
    background::Workers,
    cancel::Cancel,
    capture::{self, Limits},
};
use std::{
    process::Command,
    sync::mpsc,
    time::{Duration, Instant},
};

const LIMITS: Limits = Limits {
    timeout: Duration::from_secs(60),
    bytes: 1024,
};
const PROMPT: Duration = Duration::from_secs(3);

/// A command that runs for far longer than any of these tests may take.
fn endless() -> Command {
    #[cfg(windows)]
    {
        let mut command = Command::new(orin_process::launch::shell_program());
        command.args(["/D", "/C", "ping.exe -n 60 127.0.0.1 >nul"]);
        command
    }
    #[cfg(unix)]
    {
        let mut command = Command::new("/bin/sh");
        command.args(["-c", "sleep 60"]);
        command
    }
}

#[test]
fn integration_a_cancelled_command_is_stopped_and_reported() {
    let cancel = Cancel::new();
    let raise = cancel.clone();
    let raiser = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(200));
        raise.cancel();
    });
    let started = Instant::now();
    let error = capture::output_until(&mut endless(), LIMITS, &cancel).unwrap_err();
    assert!(error.to_string().contains("stopped"), "{error}");
    assert!(started.elapsed() < PROMPT);
    raiser.join().unwrap();
}

#[test]
fn regression_closing_the_pool_stops_the_command_a_job_waits_for() {
    // Quitting used to wait its whole limit for a status check, which could run for 20 s.
    let mut workers = Workers::new(1, 1).unwrap();
    let (started, running) = mpsc::channel();
    let (ended, result) = mpsc::channel();
    workers
        .submit(move || {
            started.send(()).unwrap();
            let captured = capture::output(&mut endless(), LIMITS.timeout, LIMITS.bytes);
            ended.send(captured.is_err()).unwrap();
        })
        .unwrap();
    running.recv_timeout(Duration::from_secs(5)).unwrap();
    let closing = Instant::now();
    workers.shutdown();
    assert!(closing.elapsed() < PROMPT, "{:?}", closing.elapsed());
    assert!(result.recv_timeout(Duration::from_secs(1)).unwrap());
}
