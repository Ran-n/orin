// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/27 00:32:27.076622
//+ Revised: 	2026/11/27 00:46:28.579983
// -----------------------------------------------------------------------------

//! The control loop: a write that fails because the shell just exited gives way to the exit.

use super::Command;
use crate::{
    fake_shell::{owned_process, worker},
    screen::{TerminalScreen, lock},
};
use std::{
    io,
    sync::{Arc, Mutex, mpsc::sync_channel},
    time::{Duration, Instant},
};

/// A console the shell has left: every write fails.
struct Closed;

impl io::Write for Closed {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::ErrorKind::BrokenPipe.into())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn shell_with_closed_console(commands: &[Command]) -> crate::screen::SharedScreen {
    let (mut child, tree) = owned_process();
    let mut screen = TerminalScreen::new(4, 20).unwrap();
    screen.mark_running();
    let screen = Arc::new(Mutex::new(screen));
    let (send, received) = sync_channel(8);
    for command in commands {
        let copy = match command {
            Command::Write(bytes) => Command::Write(bytes.clone()),
            Command::Exited(code) => Command::Exited(*code),
            Command::Stop => Command::Stop,
            Command::WaitFailed(message) => Command::WaitFailed(message.clone()),
            _ => unreachable!("only writes and exits are sent here"),
        };
        send.send(copy).unwrap();
    }
    drop(send);
    let mut worker = worker(Arc::new(tree), screen.clone(), received);
    worker.writer = Box::new(Closed);
    worker.run();
    child.wait().unwrap();
    screen
}

#[test]
fn regression_a_key_typed_as_the_shell_exits_shows_the_exit() {
    // The failed write ended the loop first, and the panel said "Terminal failed" with no code.
    let screen = shell_with_closed_console(&[Command::Write(b"x".to_vec()), Command::Exited(3)]);
    let snapshot = lock(&screen).snapshot();
    assert_eq!((snapshot.exit_code, snapshot.error), (Some(3), None));
}

#[test]
fn unit_a_write_that_fails_with_the_shell_still_there_says_so() {
    let screen = shell_with_closed_console(&[Command::Write(b"x".to_vec())]);
    let snapshot = lock(&screen).snapshot();
    assert_eq!(snapshot.exit_code, None);
    assert!(snapshot.error.is_some(), "the failure is shown");
}

/// What a failed write gives once `then` arrives in the grace it waits for the shell's exit.
fn after_a_failed_write(then: Command) -> (anyhow::Result<()>, crate::screen::SharedScreen) {
    let (mut child, tree) = owned_process();
    let mut screen = TerminalScreen::new(4, 20).unwrap();
    screen.mark_running();
    let screen = Arc::new(Mutex::new(screen));
    let (send, received) = sync_channel(2);
    send.send(then).unwrap();
    let mut worker = worker(Arc::new(tree), screen.clone(), received);
    let started = Instant::now();
    let result = worker.failed_unless_exited(anyhow::anyhow!("broken pipe"));
    assert!(
        started.elapsed() < Duration::from_millis(400),
        "it waited the whole grace"
    );
    // Without its sender the stop doesn't wait for an exit nobody will tell.
    drop(send);
    drop(worker);
    child.wait().unwrap();
    (result, screen)
}

#[test]
fn regression_a_stop_after_a_failed_write_stops_at_once_and_quietly() {
    // The wait for the exit took the stop as nothing, and the session being closed was said to
    // have failed.
    let (result, _) = after_a_failed_write(Command::Stop);
    assert!(result.is_ok());
}

#[test]
fn regression_a_shell_lost_after_a_failed_write_says_so() {
    // The wait took it as nothing, and the stop then waited for an exit nobody was left to tell.
    let (result, screen) = after_a_failed_write(Command::WaitFailed("no child".into()));
    let error = result.unwrap_err().to_string();
    assert!(error.contains("Cannot watch the shell"), "{error}");
    assert!(!lock(&screen).snapshot().running);
}
