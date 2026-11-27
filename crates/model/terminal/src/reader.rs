// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:48.514685
//+ Revised: 	2026/11/18 18:40:18.867620
// -----------------------------------------------------------------------------

//! Reading the shell's output into the screen, and answering the questions it asks.

mod replies;

#[cfg(test)]
mod tests;

use crate::{
    queries::QueryResponder,
    screen::{SharedScreen, lock},
    worker::Command,
};
use replies::{process_chunk, send_reply, wake_worker};
use std::{
    io::{self, Read},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::SyncSender,
    },
};

/// How much output is taken in one read.
const READ_BYTES: usize = 8_192;

/// How many answers to the shell's terminal queries may wait for the input writer. A program
/// that keeps asking without reading (a file full of cursor-position queries sent to the
/// screen) would otherwise queue answers without limit.
pub(super) const REPLY_CAPACITY: usize = 64;

/// Where the output reader sends what it reads: the screen it feeds, the session's stop flag,
/// and the channels it answers the shell's queries through.
pub(super) struct OutputSinks {
    pub screen: SharedScreen,
    pub shutdown: Arc<AtomicBool>,
    pub replies: SyncSender<Vec<u8>>,
    pub wake: SyncSender<Command>,
}

/// The output reader's state: where it sends output, and the queries it is answering.
struct OutputPump {
    sinks: OutputSinks,
    queries: QueryResponder,
}

pub(super) fn read_output(mut reader: Box<dyn Read + Send>, sinks: OutputSinks) {
    let mut pump = OutputPump {
        sinks,
        queries: QueryResponder::default(),
    };
    let mut buffer = [0; READ_BYTES];
    while let Some(length) = pump.next_length(reader.as_mut(), &mut buffer) {
        pump.relay(&buffer[..length]);
    }
}

impl OutputPump {
    /// The length of the next read, or `None` when the output has ended or the session is stopping.
    fn next_length(&self, reader: &mut dyn Read, buffer: &mut [u8]) -> Option<usize> {
        loop {
            match reader.read(buffer) {
                Ok(0) => return None,
                Ok(length) => return Some(length),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) if expected_eof(&error) || self.stopping() => {
                    return None;
                }
                Err(error) => {
                    report_read_failure(&self.sinks.screen, &error);
                    return None;
                }
            }
        }
    }

    /// Whether the session is stopping, when a failed read is expected.
    fn stopping(&self) -> bool {
        self.sinks.shutdown.load(Ordering::Acquire)
    }

    /// Parse one read, then hand its answers to the worker without ever waiting for it.
    fn relay(&mut self, chunk: &[u8]) {
        let OutputSinks {
            screen,
            shutdown,
            replies,
            wake,
        } = &self.sinks;
        let reply = process_chunk(screen, &mut self.queries, chunk);
        if send_reply(replies, reply, screen, shutdown) {
            wake_worker(wake);
        }
    }
}

fn report_read_failure(screen: &SharedScreen, error: &io::Error) {
    tracing::error!(%error, "terminal output read failed");
    lock(screen).set_error(format!("Cannot read terminal output: {error}"));
}

/// Windows reports a closed pipe as `ERROR_BROKEN_PIPE` or `ERROR_NO_DATA`.
#[cfg(windows)]
const PIPE_CLOSED: [i32; 2] = [109, 232];

fn expected_eof(error: &io::Error) -> bool {
    if matches!(
        error.kind(),
        io::ErrorKind::BrokenPipe | io::ErrorKind::UnexpectedEof
    ) {
        return true;
    }
    #[cfg(unix)]
    {
        error.raw_os_error() == Some(libc::EIO)
    }
    #[cfg(windows)]
    {
        error
            .raw_os_error()
            .is_some_and(|code| PIPE_CLOSED.contains(&code))
    }
}
