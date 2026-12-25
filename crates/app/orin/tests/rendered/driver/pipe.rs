/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 11:58:45.691555
+ Revised: 	2026/12/24 20:23:01.528053
*/

//! The two ends of the driver's pipe to one Orin: a request a line, answered in order. Its windows
//! share it, as outside Windows their input goes through it too.

use crate::rendered::protocol::response_reader;
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    io::Write,
    process::{Child, ChildStdin},
    sync::mpsc::Receiver,
    time::Duration,
};

/// How long Orin gets to answer: its first frame waits for the system to open the shader compiler's and
/// the fonts' files, which has taken over 15 s on a busy disk.
const ANSWER: Duration = Duration::from_secs(45);

pub struct Pipe {
    input: RefCell<ChildStdin>,
    responses: Receiver<Value>,
    sequence: Cell<u64>,
}

impl Pipe {
    /// Of `child`, started with both ends piped.
    pub fn of(child: &mut Child) -> Result<Self> {
        let input = child.stdin.take().context("driver stdin was not piped")?;
        let output = child.stdout.take().context("driver stdout was not piped")?;
        Ok(Self {
            input: RefCell::new(input),
            responses: response_reader(output),
            sequence: Cell::new(0),
        })
    }

    pub fn request(&self, mut command: Value) -> Result<Value> {
        let id = self.send(&mut command)?;
        let response = self
            .responses
            .recv_timeout(ANSWER)
            .with_context(|| format!("no answer to {command} within {ANSWER:?}"))?;
        ensure!(
            response["id"] == id,
            "driver response ID mismatch: {response}"
        );
        ensure!(
            response["ok"] == true,
            "driver rejected command: {response}"
        );
        Ok(response)
    }

    /// Write `command` under the next number, which is returned, without waiting for its answer.
    pub fn send(&self, command: &mut Value) -> Result<u64> {
        let id = self.sequence.get() + 1;
        self.sequence.set(id);
        command["id"] = json!(id);
        let mut input = self.input.borrow_mut();
        writeln!(input, "{command}")?;
        input.flush()?;
        Ok(id)
    }
}
