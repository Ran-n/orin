/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 17:28:14.881191
+ Revised: 	2026/12/24 13:44:48.374271
*/

//! Isolated UI-test protocol; input is cancellable and never controls the real cursor.

mod account_state;
mod agents_state;
mod changes_state;
mod chats_state;
mod commands;
mod input;
#[cfg(target_os = "macos")]
mod pointer;
mod reader;
mod regions_state;
mod state;

use serde::Deserialize;
use serde_json::Value;
use std::{
    io::{self, Write},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver},
    },
    thread::{self, JoinHandle},
};

const READER_THREAD: &str = "orin-ui-driver";
/// Requests waiting for the window; a test driver sends one at a time.
const QUEUE: usize = 32;

#[derive(Deserialize)]
pub struct Request {
    pub id: u64,
    pub command: String,
    pub width: Option<f32>,
    pub height: Option<f32>,
    /// A shortcut such as `ctrl-b`, for the `key` command.
    pub keys: Option<String>,
    /// Files for the `attach` and `drop_picture` commands, handed over as a drop would, and the one
    /// path the next picker answers for `pick`.
    #[serde(default)]
    pub paths: Vec<std::path::PathBuf>,
    /// The folder of the chat whose window the input is for; the main window's without one.
    pub window: Option<String>,
    /// What the pointer does, where the system's own isn't used for it.
    #[cfg(target_os = "macos")]
    #[serde(flatten)]
    pub pointer: pointer::Pointer,
    /// What `type` types.
    pub text: Option<String>,
}

pub struct Driver {
    pub receiver: Receiver<Request>,
    stop: Arc<AtomicBool>,
    reader: Option<JoinHandle<()>>,
}

impl Driver {
    pub fn new() -> io::Result<Self> {
        let (sender, receiver) = mpsc::sync_channel(QUEUE);
        let stop = Arc::new(AtomicBool::new(false));
        let cancelled = stop.clone();
        let reader = thread::Builder::new()
            .name(READER_THREAD.into())
            .spawn(move || reader::read_requests(&sender, &cancelled))?;
        Ok(Self {
            receiver,
            stop,
            reader: Some(reader),
        })
    }
}

impl Drop for Driver {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        let Some(reader) = self.reader.take() else {
            return;
        };
        if !reader.is_finished() {
            // Blocked on stdin, which only the test that started Orin can close; the thread ends
            // with the process. The flag above stops it before its next read, and a line it still
            // holds finds the window gone and stops it too.
            tracing::debug!("UI driver reader still waiting on stdin; it ends with Orin");
            return;
        }
        if reader.join().is_err() {
            tracing::error!("UI driver reader failed");
        }
    }
}

/// Answer the test driver with one `@@{...}` line on stdout.
fn reply(value: Value) {
    let mut output = io::stdout().lock();
    if writeln!(output, "@@{value}")
        .and_then(|_| output.flush())
        .is_err()
    {
        tracing::warn!("UI driver output closed");
    }
}
