// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 14:00:44.626572
//+ Revised: 	2026/11/26 15:30:43.926916
// -----------------------------------------------------------------------------

//! A session's input queue, with a worker that only runs when the test lets it.

use super::*;
use crate::{
    TerminalScreen,
    fake_shell::{NoKiller, lasting_process, owned_process, worker},
};
use std::sync::{Mutex, mpsc::sync_channel};

const ROWS: u16 = 24;
const COLUMNS: u16 = 80;

#[test]
fn integration_a_resize_waits_for_room_in_a_full_queue_and_then_happens() {
    let (mut child, tree) = owned_process();
    let tree = Arc::new(tree);
    let screen = Arc::new(Mutex::new(TerminalScreen::new(ROWS, COLUMNS).unwrap()));
    let (commands, received) = sync_channel(QUEUE_CAPACITY);
    let worker = worker(tree.clone(), screen.clone(), received);
    let session = Session {
        commands: commands.clone(),
        screen,
        shutdown: worker.shutdown.clone(),
        running: worker.running.clone(),
        tree,
        killer: Box::new(NoKiller),
        controller: None,
        reader: None,
        process_id: None,
        ended: false,
    };
    while session.try_write(b"x").unwrap() {}

    assert!(!session.try_resize(10, 40).unwrap(), "the queue is full");
    assert!(session.resize(10, 40).is_err(), "resize reports it instead");
    assert!(session.try_resize(0, 40).is_err(), "a real failure");
    assert_eq!(session.snapshot().rows.len(), usize::from(ROWS));

    let draining = std::thread::spawn(move || worker.run());
    let deadline = Instant::now() + Duration::from_secs(10);
    while !session.try_resize(10, 40).unwrap() {
        assert!(Instant::now() < deadline, "the queue never drained");
        std::thread::yield_now();
    }
    commands.send(Command::Exited(0)).unwrap();
    draining.join().unwrap();
    assert_eq!(session.snapshot().rows.len(), 10);
    child.wait().unwrap();
}

#[test]
fn regression_a_session_with_no_workers_left_still_ends_its_shell() {
    // A stop skipped a session whose workers were gone, so a shell its first stop couldn't end
    // was never ended, by a second stop or by the drop.
    ends_its_processes(Shell::Running);
}

#[test]
fn regression_processes_left_after_the_shell_exited_are_still_ended() {
    // Once the shell had exited, a stop no longer asked the tree to end what it had started.
    ends_its_processes(Shell::Exited);
}

/// Whether the session's shell still runs when it is dropped.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shell {
    Running,
    Exited,
}

/// Drop a session around a lasting process, its shell in state `shell`, and check the process
/// ends.
fn ends_its_processes(shell: Shell) {
    let (mut child, tree) = lasting_process();
    let tree = Arc::new(tree);
    let (commands, _received) = sync_channel(QUEUE_CAPACITY);
    drop(Session {
        commands,
        screen: Arc::new(Mutex::new(TerminalScreen::new(ROWS, COLUMNS).unwrap())),
        shutdown: Arc::new(AtomicBool::new(false)),
        running: Arc::new(AtomicBool::new(shell == Shell::Running)),
        tree: tree.clone(),
        killer: Box::new(NoKiller),
        controller: None,
        reader: None,
        process_id: None,
        ended: false,
    });
    let deadline = Instant::now() + Duration::from_secs(10);
    let ended = loop {
        if child.try_wait().unwrap().is_some() {
            break true;
        }
        if Instant::now() > deadline {
            break false;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    if !ended {
        tree.terminate().unwrap();
        child.wait().unwrap();
    }
    assert!(ended, "the shell outlived its session");
}
