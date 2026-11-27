// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/21 23:13:48.856720
//+ Revised: 	2026/11/25 19:50:56.488469
// -----------------------------------------------------------------------------

//! Stopping a session promptly at any moment, including while its shell is still starting.

use std::{
    env,
    time::{Duration, Instant},
};

use orin_terminal::{Session, TerminalSnapshot};

/// A quit should take well under a second; the test allows more so a loaded machine doesn't fail it.
const STOP_LIMIT: Duration = Duration::from_secs(3);

fn time_stop(after: Duration) -> Duration {
    let mut session = Session::spawn_shell(&env::temp_dir(), 24, 80).unwrap();
    std::thread::sleep(after);
    let started = Instant::now();
    session.stop().unwrap();
    let took = started.elapsed();
    assert!(
        session.snapshot().exit_code.is_some(),
        "the shell was reaped"
    );
    took
}

#[test]
fn integration_stopping_while_the_shell_starts_is_prompt() {
    let slowest = (0..20).map(|_| time_stop(Duration::ZERO)).max().unwrap();

    assert!(slowest < STOP_LIMIT, "slowest stop took {slowest:?}");
}

/// Wait until the session's screen meets `condition`, failing after a generous limit.
fn wait_until(session: &Session, condition: impl Fn(&TerminalSnapshot) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !condition(&session.snapshot()) {
        assert!(Instant::now() < deadline, "{:?}", session.snapshot());
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// A session whose shell has shown its first output, so it is running for certain.
fn started() -> Session {
    let session = Session::spawn_shell(&env::temp_dir(), 24, 80).unwrap();
    wait_until(&session, |snapshot| !snapshot.text.trim().is_empty());
    session
}

#[test]
fn integration_stopping_a_running_shell_ends_its_threads_promptly() {
    let mut session = started();
    let stopping = Instant::now();
    session.stop().unwrap();
    assert!(stopping.elapsed() < STOP_LIMIT, "{:?}", stopping.elapsed());
    assert!(!session.snapshot().running);
}

#[test]
fn integration_stopping_a_shell_that_has_exited_is_prompt() {
    let mut session = started();
    session.write(b"exit\r").unwrap();
    wait_until(&session, |snapshot| !snapshot.running);
    let stopping = Instant::now();
    session.stop().unwrap();
    assert!(stopping.elapsed() < STOP_LIMIT, "{:?}", stopping.elapsed());
}

#[test]
fn integration_stopping_soon_after_the_start_is_prompt() {
    let slowest = [50, 200, 500, 1_000]
        .map(|millis| time_stop(Duration::from_millis(millis)))
        .into_iter()
        .max()
        .unwrap();

    assert!(slowest < STOP_LIMIT, "slowest stop took {slowest:?}");
}
