// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 12:52:51.466702
//+ Revised: 	2026/11/18 12:56:43.663207
// -----------------------------------------------------------------------------

//! The adapter's three pipes, handed to the transport threads once the adapter starts.

use anyhow::{Context, Result};
use std::process::{Child, ChildStderr, ChildStdin, ChildStdout};

/// The adapter's ends of the three pipes it was started with.
pub(super) struct Pipes {
    pub(super) stdin: ChildStdin,
    pub(super) stdout: ChildStdout,
    pub(super) stderr: ChildStderr,
}

impl Pipes {
    pub(super) fn take(child: &mut Child) -> Result<Self> {
        let stdin = child.stdin.take().context("Agent stdin was not created.")?;
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        Ok(Self {
            stdin,
            stdout: stdout.context("Agent stdout was not created.")?,
            stderr: stderr.context("Agent stderr was not created.")?,
        })
    }
}
