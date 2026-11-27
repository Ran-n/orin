// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:48.577611
//+ Revised: 	2026/11/26 15:30:43.870072
// -----------------------------------------------------------------------------

//! Starting a shell on a PTY, with the threads that read its output and control it.

use super::pty::{Output, Pty, ShellIo, open, supervise};
use super::*;
use crate::{
    TerminalScreen,
    reader::{OutputSinks, REPLY_CAPACITY, read_output},
    worker::{Worker, watch_exit},
};
use anyhow::Context;
use portable_pty::CommandBuilder;
use std::{
    sync::{
        Mutex,
        mpsc::{self, Receiver},
    },
    thread,
};

/// What programs in the shell are told the terminal can do.
const TERM: &str = "xterm-256color";
const COLORTERM: &str = "truecolor";

impl Session {
    /// Process startup must run on a background thread, away from the UI.
    pub fn spawn_shell(cwd: &Path, rows: u16, cols: u16) -> Result<Self> {
        Self::spawn_shell_in_path(cwd, rows, cols, None)
    }

    pub fn spawn_shell_in_path(
        cwd: &Path,
        rows: u16,
        cols: u16,
        path: Option<&std::ffi::OsStr>,
    ) -> Result<Self> {
        tracing::info!("starting terminal session");
        let mut command = crate::shell::shell_command()?;
        if let Some(path) = path {
            command.env("PATH", path);
        }
        Self::spawn_builder(command, cwd, rows, cols)
    }

    fn spawn_builder(
        mut command: CommandBuilder,
        cwd: &Path,
        rows: u16,
        cols: u16,
    ) -> Result<Self> {
        validate_size(rows, cols)?;
        ensure!(
            cwd.is_dir(),
            "The session working directory does not exist."
        );
        command.cwd(orin_process::launch::native_path(cwd));
        command.env("TERM", TERM);
        command.env("COLORTERM", COLORTERM);
        let screen = Arc::new(Mutex::new(TerminalScreen::new(rows, cols)?));
        let (mut pty, output) = open(command, rows, cols)?;
        let tree = Arc::new(supervise(&mut pty.child)?);
        Self::start_threads(pty, output, tree, screen)
    }

    fn start_threads(
        pty: Pty,
        output: Output,
        tree: Arc<ProcessTree>,
        screen: SharedScreen,
    ) -> Result<Self> {
        let (commands, receiver) = mpsc::sync_channel(QUEUE_CAPACITY);
        let mut session = Self::unstarted(&pty, commands, tree, screen);
        session.start(pty, output, receiver)?;
        Ok(session)
    }

    /// Starts the exit watch, the output reader and the control worker for the shell in `pty`.
    fn start(&mut self, pty: Pty, output: Output, receiver: Receiver<Command>) -> Result<()> {
        // Replies to the shell's terminal queries go through the worker, so the output reader
        // never waits on the input writer (which can block while the shell's output backs up).
        let (replies, reply_receiver) = mpsc::sync_channel(REPLY_CAPACITY);
        let (child, io) = pty.into_parts();
        let mut worker = self.worker(io, receiver, reply_receiver);
        lock(&self.screen).mark_running();
        // The worker sleeps until a command comes; this thread sends one when the shell exits.
        worker.waiter = Some(watch_exit(child, self.commands.clone())?);
        self.reader = Some(self.start_reader(output, replies)?);
        // If the worker can't start, dropping the session stops the shell and joins the reader.
        let controller = named("orin-pty-control", move || worker.run())
            .context("Cannot start terminal worker.")?;
        self.controller = Some(controller);
        Ok(())
    }

    fn start_reader(&self, output: Output, replies: SyncSender<Vec<u8>>) -> Result<JoinHandle<()>> {
        let sinks = OutputSinks {
            screen: self.screen.clone(),
            shutdown: self.shutdown.clone(),
            replies,
            wake: self.commands.clone(),
        };
        Ok(named("orin-pty-reader", move || {
            read_output(output, sinks)
        })?)
    }

    /// The session for a shell that is running but has no threads yet.
    fn unstarted(
        pty: &Pty,
        commands: SyncSender<Command>,
        tree: Arc<ProcessTree>,
        screen: SharedScreen,
    ) -> Self {
        Self {
            commands,
            screen,
            shutdown: Arc::new(AtomicBool::new(false)),
            running: Arc::new(AtomicBool::new(true)),
            tree,
            killer: pty.child.clone_killer(),
            controller: None,
            reader: None,
            process_id: pty.child.process_id(),
            ended: false,
        }
    }

    /// The worker that controls the shell and shares this session's state.
    fn worker(
        &self,
        (master, writer): ShellIo,
        commands: Receiver<Command>,
        replies: Receiver<Vec<u8>>,
    ) -> Worker {
        Worker {
            killer: self.killer.clone_killer(),
            waiter: None,
            master: Some(master),
            writer,
            replies,
            tree: self.tree.clone(),
            screen: self.screen.clone(),
            shutdown: self.shutdown.clone(),
            running: self.running.clone(),
            commands,
            reaped: false,
        }
    }
}

fn named(name: &str, task: impl FnOnce() + Send + 'static) -> std::io::Result<JoinHandle<()>> {
    thread::Builder::new().name(name.into()).spawn(task)
}
