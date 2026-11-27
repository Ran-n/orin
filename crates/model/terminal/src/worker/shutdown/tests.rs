// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 17:04:13.790621
//+ Revised: 	2026/11/25 19:50:56.256784
// -----------------------------------------------------------------------------

//! Stopping a shell whose exit waits for its console to close, or can't be learned at all.

use super::Command;
use crate::{
    fake_shell::{owned_process, worker},
    screen::{SharedScreen, TerminalScreen, lock},
};
use portable_pty::{MasterPty, PtySize};
use std::{
    io,
    sync::{
        Arc, Mutex,
        mpsc::{SyncSender, sync_channel},
    },
    time::{Duration, Instant},
};

/// Far shorter than the limit a stop waits for an exit, and long enough for a loaded machine.
const PROMPT: Duration = Duration::from_secs(2);

/// A console whose closing lets the shell's exit be noticed, as a console host that holds an
/// attaching process does.
struct HoldingConsole(SyncSender<Command>);

impl Drop for HoldingConsole {
    fn drop(&mut self) {
        let _ = self.0.send(Command::Exited(1));
    }
}

impl MasterPty for HoldingConsole {
    fn resize(&self, _: PtySize) -> anyhow::Result<()> {
        Ok(())
    }
    fn get_size(&self) -> anyhow::Result<PtySize> {
        Ok(PtySize::default())
    }
    fn try_clone_reader(&self) -> anyhow::Result<Box<dyn io::Read + Send>> {
        Ok(Box::new(io::empty()))
    }
    fn take_writer(&self) -> anyhow::Result<Box<dyn io::Write + Send>> {
        Ok(Box::new(io::sink()))
    }
    #[cfg(unix)]
    fn process_group_leader(&self) -> Option<libc::pid_t> {
        None
    }
    #[cfg(unix)]
    fn as_raw_fd(&self) -> Option<std::os::fd::RawFd> {
        None
    }
    #[cfg(unix)]
    fn tty_name(&self) -> Option<std::path::PathBuf> {
        None
    }
}

/// A running shell's screen.
fn running_screen() -> SharedScreen {
    let mut screen = TerminalScreen::new(4, 20).unwrap();
    screen.mark_running();
    Arc::new(Mutex::new(screen))
}

#[test]
fn regression_the_console_closes_before_the_shells_exit_is_waited_for() {
    // Waiting first held the stop for its whole limit, twice.
    let (mut child, tree) = owned_process();
    let screen = running_screen();
    let (commands, received) = sync_channel(4);
    let mut worker = worker(Arc::new(tree), screen.clone(), received);
    worker.master = Some(Box::new(HoldingConsole(commands)));
    let started = Instant::now();

    worker.cleanup();

    assert!(started.elapsed() < PROMPT);
    let snapshot = lock(&screen).snapshot();
    assert_eq!((snapshot.exit_code, snapshot.error), (Some(1), None));
    child.wait().unwrap();
}

#[test]
fn regression_a_shell_whose_exit_is_never_learned_is_not_shown_running() {
    // It stayed "running" for good, so no new shell could start in its panel.
    let (mut child, tree) = owned_process();
    let screen = running_screen();
    let (_, received) = sync_channel(4);

    worker(Arc::new(tree), screen.clone(), received).cleanup();

    let snapshot = lock(&screen).snapshot();
    assert!(!snapshot.running);
    assert!(snapshot.error.is_some(), "the failure stays shown");
    child.wait().unwrap();
}

#[test]
fn regression_a_shell_that_cannot_be_watched_stops_at_once_and_says_so() {
    // The stop waited its whole limit for an exit nobody was left to report, then replaced the
    // reason with another.
    let (mut child, tree) = owned_process();
    let screen = running_screen();
    let (commands, received) = sync_channel(4);
    commands
        .send(Command::WaitFailed("no child".into()))
        .unwrap();
    let started = Instant::now();

    worker(Arc::new(tree), screen.clone(), received).run();

    assert!(started.elapsed() < PROMPT);
    let snapshot = lock(&screen).snapshot();
    let error = snapshot.error.unwrap();
    assert!(error.contains("Cannot watch the shell"), "{error}");
    assert!(!snapshot.running);
    child.wait().unwrap();
}
