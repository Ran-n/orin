// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 17:35:23.056525
//+ Revised: 	2026/11/25 19:50:52.071247
// -----------------------------------------------------------------------------

//! The adapter's pipes: messages read line by line from its output, written to its input, and its
//! diagnostics drained.
//!
//! Doesn't own: what a message means (`protocol.rs`, `engine.rs`).

use std::{
    io::{BufRead, BufReader, Read, Write},
    process::{ChildStderr, ChildStdin, ChildStdout},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, SyncSender},
    },
};

use anyhow::Result;
use serde_json::Value;

use super::{
    engine::Event,
    protocol::{self, MAX_FRAME_BYTES},
};

/// Why the adapter's output can't be read any further. The text is for the user; what the reader
/// or the parser said is only logged.
#[derive(Debug, thiserror::Error)]
pub(super) enum OutputError {
    #[error(
        "The agent's adapter sent a message over Orin's {} MiB limit, so the session ended. Start a new session.",
        MAX_FRAME_BYTES >> 20
    )]
    TooLong,
    #[error(
        "The agent's adapter stopped in the middle of a message. Check its CLI installation and sign-in, then start a new session."
    )]
    CutOff,
    #[error(
        "The agent's adapter sent a message Orin can't read, so the session ended. Update the adapter, then start a new session."
    )]
    Unreadable(anyhow::Error),
}

const INPUT_CLOSED: &str = "The agent's adapter stopped accepting messages. Check its CLI installation and sign-in, then start a new session.";

/// Hand `event` to the engine, waiting while its queue is full. Nothing is sent once the session
/// is stopping, and a gone engine (the session ended) returns at once.
pub(super) fn send(sender: &SyncSender<Event>, shutdown: &AtomicBool, event: Event) {
    if shutdown.load(Ordering::Acquire) {
        return;
    }
    if sender.send(event).is_err() {
        tracing::debug!(target: "orin::agents", "agent event arrived after the session ended");
    }
}

pub(super) fn read_stdout(
    stdout: ChildStdout,
    sender: SyncSender<Event>,
    shutdown: Arc<AtomicBool>,
) {
    let mut reader = BufReader::new(stdout);
    while !shutdown.load(Ordering::Acquire) {
        let event = match read_frame(&mut reader) {
            Ok(Some(frame)) => Event::Frame(frame),
            Ok(None) => Event::Eof,
            Err(error) => {
                // A parser names a position, never the text at it.
                tracing::warn!(target: "orin::agents", ?error, "adapter output could not be read");
                Event::TransportError(error.to_string())
            }
        };
        // End of the stream and invalid output both end the reader.
        let ends_stream = !matches!(event, Event::Frame(_));
        send(&sender, &shutdown, event);
        if ends_stream {
            return;
        }
    }
}

/// The next message. A line that isn't a JSON object is something the adapter, or the launcher it
/// runs under, printed for people: it says nothing about the session, so it is skipped.
pub(super) fn read_frame(reader: &mut impl BufRead) -> Result<Option<Value>, OutputError> {
    while let Some(line) = read_line(reader)? {
        let text = line.trim_ascii();
        if text.first() == Some(&b'{') {
            return protocol::decode(text)
                .map(Some)
                .map_err(OutputError::Unreadable);
        }
        if !text.is_empty() {
            tracing::warn!(target: "orin::agents", bytes = line.len(), "adapter printed a line that is no message (not logged)");
        }
    }
    Ok(None)
}

/// One whole line; `None` at the end of the output.
fn read_line(reader: &mut impl BufRead) -> Result<Option<Vec<u8>>, OutputError> {
    let mut bytes = Vec::new();
    let length = reader
        .take((MAX_FRAME_BYTES + 1) as u64)
        .read_until(b'\n', &mut bytes)
        .map_err(|error| OutputError::Unreadable(error.into()))?;
    if length == 0 {
        return Ok(None);
    }
    if length > MAX_FRAME_BYTES {
        return Err(OutputError::TooLong);
    }
    if bytes.last() != Some(&b'\n') {
        return Err(OutputError::CutOff);
    }
    Ok(Some(bytes))
}

pub(super) fn write_stdin(
    mut stdin: ChildStdin,
    receiver: Receiver<Value>,
    sender: SyncSender<Event>,
    shutdown: Arc<AtomicBool>,
) {
    // Ends when the engine drops its sender, which it does when the session ends.
    while let Ok(frame) = receiver.recv() {
        if shutdown.load(Ordering::Acquire) {
            return;
        }
        if let Err(error) = write_frame(&mut stdin, &frame) {
            tracing::warn!(target: "orin::agents", %error, "message could not be written to the adapter");
            send(
                &sender,
                &shutdown,
                Event::TransportError(INPUT_CLOSED.into()),
            );
            return;
        }
    }
}

fn write_frame(writer: &mut impl Write, frame: &Value) -> Result<()> {
    serde_json::to_writer(&mut *writer, frame)?;
    writer.write_all(b"\n")?;
    writer.flush()?;
    Ok(())
}

pub(super) fn drain_stderr(mut stderr: ChildStderr, shutdown: Arc<AtomicBool>) {
    let mut buffer = [0; 4_096];
    // Adapter diagnostics may contain credentials: only their size is ever logged, so a
    // failed start still shows that the adapter complained.
    let mut written = 0_u64;
    while !shutdown.load(Ordering::Acquire) {
        match stderr.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => written += count as u64,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error) => {
                tracing::debug!(%error, "ACP diagnostics stream closed");
                break;
            }
        }
    }
    if written > 0 {
        tracing::info!(target: "orin::agents", bytes = written, "ACP adapter wrote diagnostics (not logged)");
    }
}
