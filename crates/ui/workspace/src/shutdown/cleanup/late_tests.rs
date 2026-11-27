// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/27 02:40:22.919560
//+ Revised: 	2026/11/27 03:23:01.772229
// -----------------------------------------------------------------------------

//! What a quit does with work that outlives its limit: an install replacing the program is waited
//! for, and a failure that comes back too late to be shown is logged.

use super::{SAVE_TIME, note_dropped, tests::cleanup, wait_for_install};
use crate::events::Event;
use orin_process::testing::logged;
use orin_project::ProjectError;
use orin_ui_update::update_actions::UpdateThread;
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

#[test]
fn regression_a_quit_waits_for_an_install_replacing_the_program() {
    // The install was cut off with the other stops, which could leave no program to start.
    let folder = tempfile::tempdir().expect("a temporary folder");
    let finished = Arc::new(AtomicBool::new(false));
    let done = finished.clone();
    let install = std::thread::spawn(move || {
        std::thread::sleep(SAVE_TIME * 3);
        done.store(true, Ordering::Release);
    });
    let mut cleanup = cleanup(folder.path());
    cleanup.download = Some(UpdateThread::Installing(install));
    cleanup.run(SAVE_TIME + Duration::from_millis(300));
    assert!(
        finished.load(Ordering::Acquire),
        "the quit ended before the install"
    );
}

#[test]
fn regression_a_session_end_is_not_held_by_an_install() {
    // Run on the UI thread, it held the window past the five seconds Windows gives before it
    // calls the program unresponsive.
    let folder = tempfile::tempdir().expect("a temporary folder");
    let (_never, forever) = std::sync::mpsc::channel::<()>();
    let install = std::thread::spawn(move || {
        assert!(forever.recv_timeout(Duration::from_secs(60)).is_err());
    });
    let mut cleanup = cleanup(folder.path());
    cleanup.download = Some(UpdateThread::Installing(install));
    let limit = SAVE_TIME + Duration::from_millis(300);
    let started = Instant::now();
    cleanup.run_by(started + limit);
    // Well inside the five seconds, with room for a loaded machine.
    assert!(
        started.elapsed() < limit + Duration::from_secs(2),
        "{:?}",
        started.elapsed()
    );
}

#[test]
fn regression_a_save_that_fails_after_the_window_closed_is_logged() {
    // It was dropped with the other late results, and nothing said the edit wasn't saved.
    let failed = Event::FileSaved {
        generation: 1,
        group: 0,
        result: Err(ProjectError::Io {
            path: "a.rs".into(),
            source: std::io::Error::other("the disk is full"),
        }),
    };
    let log = logged(|| note_dropped(&failed));
    assert!(
        log.contains("ERROR") && log.contains("the disk is full"),
        "{log}"
    );
    let read = Event::Saved(Ok(()));
    assert!(
        logged(|| note_dropped(&read)).is_empty(),
        "only failures are logged"
    );
}

#[test]
fn regression_the_wait_for_an_install_ends_at_its_limit() {
    // Run on the quitting thread when no thread could be started for it, it waited for as long
    // as the install took.
    let (_never, forever) = std::sync::mpsc::channel::<()>();
    let install = std::thread::spawn(move || {
        assert!(forever.recv_timeout(Duration::from_secs(60)).is_err());
    });
    let started = Instant::now();
    wait_for_install(install, started + Duration::from_millis(200));
    assert!(
        started.elapsed() < Duration::from_secs(2),
        "{:?}",
        started.elapsed()
    );
}

#[test]
fn regression_a_terminal_that_fails_to_start_after_the_window_closed_is_logged() {
    // Late sessions that started were stopped; one that failed went without a word.
    let failed = Event::Shell {
        generation: 1,
        result: Err(std::io::Error::other("no shell found").into()),
    };
    let log = logged(|| note_dropped(&failed));
    assert!(
        log.contains("ERROR") && log.contains("no shell found"),
        "{log}"
    );
}

#[test]
fn regression_an_agent_that_fails_to_start_after_the_window_closed_is_logged() {
    let failed = Event::Agent {
        generation: 1,
        provider: orin_agents::Provider::Claude,
        result: Err(std::io::Error::other("no agent found").into()),
    };
    let log = logged(|| note_dropped(&failed));
    assert!(
        log.contains("ERROR") && log.contains("no agent found"),
        "{log}"
    );
}
