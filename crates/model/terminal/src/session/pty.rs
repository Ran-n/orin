// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 13:03:41.490972
//+ Revised: 	2026/11/27 00:46:28.792479
// -----------------------------------------------------------------------------

//! The PTY a shell runs on: its child process, the ends that control it, and how it is opened
//! and put under supervision.

use crate::{process_tree::ProcessTree, worker::pty_size};
use anyhow::{Context, Result};
use portable_pty::{Child, CommandBuilder, MasterPty, native_pty_system};
use std::io::{Read, Write};

/// The shell's process and the ends of its PTY that control it.
pub(super) struct Pty {
    pub(super) child: Box<dyn Child + Send + Sync>,
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
}

pub(super) type Output = Box<dyn Read + Send>;

/// The PTY ends the control worker drives: the master for resizing, and the input writer.
pub(super) type ShellIo = (Box<dyn MasterPty + Send>, Box<dyn Write + Send>);

impl Pty {
    /// The shell's child, which the exit watch takes, and the PTY ends the worker drives.
    pub(super) fn into_parts(self) -> (Box<dyn Child + Send + Sync>, ShellIo) {
        (self.child, (self.master, self.writer))
    }
}

/// Open a PTY of the given size and start `command` on it.
pub(super) fn open(command: CommandBuilder, rows: u16, cols: u16) -> Result<(Pty, Output)> {
    let pair = native_pty_system().openpty(pty_size(rows, cols))?;
    let reader = pair.master.try_clone_reader()?;
    let writer = pair.master.take_writer()?;
    let child = pair
        .slave
        .spawn_command(command)
        .context("Cannot launch terminal process.")?;
    drop(pair.slave);
    let pty = Pty {
        child,
        master: pair.master,
        writer,
    };
    Ok((pty, reader))
}

/// Take charge of everything the shell starts; a shell that can't be supervised is stopped. On
/// Windows the shell joins its job just after it starts, since `portable-pty` starts it running:
/// a program it launches in those first moments is outside the job, and isn't stopped with it.
pub(super) fn supervise(child: &mut Box<dyn Child + Send + Sync>) -> Result<ProcessTree> {
    let attached = ProcessTree::attach_pty(&**child);
    if attached.is_err() {
        if let Err(error) = child.kill() {
            tracing::warn!(%error, "unsupervised terminal could not be stopped");
        }
        if let Err(error) = child.wait() {
            tracing::error!(%error, "unsupervised terminal could not be reaped");
        }
    }
    attached
}
