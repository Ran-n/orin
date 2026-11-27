// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 13:56:48.748919
//+ Revised: 	2026/11/26 15:30:43.758670
// -----------------------------------------------------------------------------

//! Stand-ins for a shell, so a test can drive a worker step by step without a PTY.

use crate::{
    process_tree::ProcessTree,
    screen::SharedScreen,
    worker::{Command, Worker},
};
use portable_pty::ChildKiller;
use std::{
    io,
    process::Child,
    sync::{
        Arc,
        atomic::AtomicBool,
        mpsc::{Receiver, sync_channel},
    },
};

/// Kills nothing: the process a test owns ends by itself.
#[derive(Debug)]
pub(crate) struct NoKiller;

impl ChildKiller for NoKiller {
    fn kill(&mut self) -> io::Result<()> {
        Ok(())
    }
    fn clone_killer(&self) -> Box<dyn ChildKiller + Send + Sync> {
        Box::new(Self)
    }
}

/// A real process to own, since a tree can't exist without one.
pub(crate) fn owned_process() -> (Child, ProcessTree) {
    let mut command = std::process::Command::new(orin_process::launch::shell_program());
    #[cfg(windows)]
    command.args(["/D", "/C", "exit"]);
    #[cfg(unix)]
    command.args(["-c", "exit"]);
    orin_process::configure(&mut command);
    let child = command.spawn().unwrap();
    let tree = ProcessTree::attach_child(&child).unwrap();
    (child, tree)
}

/// A real process that runs for a minute unless it is ended.
pub(crate) fn lasting_process() -> (Child, ProcessTree) {
    let mut command = std::process::Command::new(orin_process::launch::shell_program());
    #[cfg(windows)]
    command.args(["/D", "/C", "ping -n 60 127.0.0.1 >NUL"]);
    #[cfg(unix)]
    command.args(["-c", "sleep 60"]);
    orin_process::configure(&mut command);
    let child = command.spawn().unwrap();
    let tree = ProcessTree::attach_child(&child).unwrap();
    (child, tree)
}

/// A worker for a shell with no console, which hears of the world only through `commands`.
pub(crate) fn worker(
    tree: Arc<ProcessTree>,
    screen: SharedScreen,
    commands: Receiver<Command>,
) -> Worker {
    let (_, replies) = sync_channel(1);
    Worker {
        killer: Box::new(NoKiller),
        waiter: None,
        writer: Box::new(io::sink()),
        replies,
        master: None,
        tree,
        screen,
        shutdown: Arc::new(AtomicBool::new(false)),
        running: Arc::new(AtomicBool::new(true)),
        commands,
        reaped: false,
    }
}
