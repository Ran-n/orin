// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:40.909398
//+ Revised: 	2026/11/29 03:04:38.121193
// -----------------------------------------------------------------------------

//! The driver's reader thread: one JSON request per line of stdin. It blocks on stdin, so an idle
//! driven window costs no wake-ups; `quit`, a closed stdin or the end of the process stops it.

use super::{Request, reply};
use serde_json::json;
use std::{
    io::{self, Read},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{SyncSender, TrySendError},
    },
};

const CHUNK: usize = 4096;
/// The most a single request may take before the driver is judged broken.
const MAX_PENDING: usize = 65_536;
const QUIT: &str = "quit";

/// Whether the reader goes on after a request.
#[derive(PartialEq)]
enum Next {
    Continue,
    Stop,
}

fn refuse(id: u64, error: &str) {
    reply(json!({"id": id, "ok": false, "error": error}));
}

/// Read requests until stdin closes, the driver is dropped, or `quit` arrives.
pub(super) fn read_requests(sender: &SyncSender<Request>, cancelled: &AtomicBool) {
    let mut reader = Reader::new();
    while !cancelled.load(Ordering::Acquire) {
        if reader.read_and_forward(sender) == Next::Stop {
            break;
        }
    }
}

/// The reader's buffers and stdin, kept between the passes of `read_requests`.
struct Reader {
    input: io::Stdin,
    bytes: [u8; CHUNK],
    pending: Vec<u8>,
}

impl Reader {
    fn new() -> Self {
        Self {
            input: io::stdin(),
            bytes: [0_u8; CHUNK],
            pending: Vec::new(),
        }
    }

    /// Wait for input, then forward every complete line read.
    fn read_and_forward(&mut self, sender: &SyncSender<Request>) -> Next {
        let count = match self.input.read(&mut self.bytes) {
            Ok(0) => return Next::Stop,
            Err(error) => {
                tracing::warn!(target: "orin::driver", %error, "the driver's input could not be read; it stops");
                return Next::Stop;
            }
            Ok(count) => count,
        };
        self.pending.extend_from_slice(&self.bytes[..count]);
        if self.pending.len() > MAX_PENDING {
            refuse(0, "Driver request is too large.");
            return Next::Stop;
        }
        forward_lines(&mut self.pending, sender)
    }
}

/// Hand every complete line in `pending` to the window.
fn forward_lines(pending: &mut Vec<u8>, sender: &SyncSender<Request>) -> Next {
    while let Some(end) = pending.iter().position(|byte| *byte == b'\n') {
        let line = pending.drain(..=end).collect::<Vec<_>>();
        if forward(&line, sender) == Next::Stop {
            return Next::Stop;
        }
    }
    Next::Continue
}

fn forward(line: &[u8], sender: &SyncSender<Request>) -> Next {
    let Ok(request) = serde_json::from_slice::<Request>(line) else {
        refuse(0, "Invalid driver request.");
        return Next::Continue;
    };
    if request.command == QUIT {
        return forward_quit(request, sender);
    }
    let id = request.id;
    match sender.try_send(request) {
        Ok(()) => orin_process::wake::signal(),
        Err(TrySendError::Full(_)) => refuse(id, "The driver is busy."),
        // The window closed: nothing after this line is for anyone either.
        Err(TrySendError::Disconnected(_)) => {
            refuse(id, "The window is gone.");
            return Next::Stop;
        }
    }
    Next::Continue
}

/// `quit` is the last request, so it waits for room rather than being refused: refused, the
/// window would never quit and the reader would be gone.
fn forward_quit(request: Request, sender: &SyncSender<Request>) -> Next {
    let id = request.id;
    match sender.send(request) {
        Ok(()) => orin_process::wake::signal(),
        Err(_) => {
            tracing::debug!(target: "orin::driver", "the window closed before quit reached it");
            refuse(id, "The window is gone.");
        }
    }
    Next::Stop
}

#[cfg(test)]
mod tests {
    use super::{Next, Request, forward};
    use std::sync::mpsc::sync_channel;

    fn request(id: u64, command: &str) -> Request {
        Request {
            id,
            command: command.into(),
            width: None,
            height: None,
            keys: None,
            paths: Vec::new(),
        }
    }

    #[test]
    fn regression_a_request_after_the_window_closed_stops_the_reader() {
        // It was refused as "busy", and every line after it read and refused too.
        let (sender, receiver) = sync_channel(1);
        drop(receiver);
        assert!(forward(br#"{"id": 1, "command": "state"}"#, &sender) == Next::Stop);
    }

    #[test]
    fn regression_quit_waits_for_room_instead_of_being_refused() {
        // Refused as "busy", quit was lost with the reader, and the window never quit.
        let (sender, receiver) = sync_channel(1);
        sender.send(request(1, "state")).unwrap();
        let quitting =
            std::thread::spawn(move || forward(br#"{"id": 2, "command": "quit"}"#, &sender));
        assert_eq!(receiver.recv().unwrap().id, 1);
        assert_eq!(receiver.recv().unwrap().command, "quit");
        assert!(quitting.join().unwrap() == Next::Stop);
    }
}
