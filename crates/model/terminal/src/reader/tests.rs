// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 13:03:19.409575
//+ Revised: 	2026/11/25 19:50:56.085544
// -----------------------------------------------------------------------------

//! Regression tests for the output reader: query replies stay at their point, and unread
//! replies are bounded.

use super::*;
use crate::screen::TerminalScreen;
use std::{collections::VecDeque, sync::Mutex};

#[test]
fn regression_each_cursor_query_gets_the_cursor_at_that_point() {
    // A cursor query followed by more output in the same read used to get the cursor
    // from the end of the read.
    let screen: SharedScreen = Arc::new(Mutex::new(TerminalScreen::new(24, 80).unwrap()));
    let mut queries = QueryResponder::default();
    let reply = process_chunk(&screen, &mut queries, b"abc\x1b[6nlonger tail\x1b[6n");
    assert_eq!(reply, b"\x1b[1;4R\x1b[1;15R");
    assert!(lock(&screen).snapshot().text.contains("abclonger tail"));
}

#[test]
fn regression_a_full_line_reports_its_last_column_to_a_cursor_query() {
    // With the wrap still pending the parser counts one column past the grid; xterm doesn't.
    let screen: SharedScreen = Arc::new(Mutex::new(TerminalScreen::new(4, 20).unwrap()));
    let output = format!("{}\x1b[6n", "x".repeat(20));
    let reply = process_chunk(&screen, &mut QueryResponder::default(), output.as_bytes());
    assert_eq!(reply, b"\x1b[1;20R");
    assert_eq!(lock(&screen).snapshot().cursor, (0, 19));
}

#[test]
fn regression_unread_query_replies_are_dropped_not_queued_without_limit() {
    // A program that prints cursor queries without reading the answers (a file full of
    // them sent to the screen) used to queue one answer per read, without limit.
    let screen: SharedScreen = Arc::new(Mutex::new(TerminalScreen::new(24, 80).unwrap()));
    let output = b"\x1b[6n".repeat(40_000);
    let (replies, unread) = std::sync::mpsc::sync_channel(REPLY_CAPACITY);
    let (wake, woken) = std::sync::mpsc::sync_channel(1);
    let sinks = OutputSinks {
        screen: screen.clone(),
        shutdown: Arc::new(AtomicBool::new(false)),
        replies,
        wake,
    };
    read_output(Box::new(std::io::Cursor::new(output)), sinks);
    let queued = unread.try_iter().count();
    assert!(
        matches!(woken.try_recv(), Ok(Command::Replies)),
        "the worker is woken to answer"
    );
    assert!(queued > 0, "answers are still sent while there is room");
    assert!(queued <= REPLY_CAPACITY, "{queued} answers were queued");
    assert!(
        lock(&screen).snapshot().error.is_none(),
        "a full queue is not an error the user can act on"
    );
}

/// Serves each entry in turn: bytes are copied out, an error is returned, and an empty script
/// ends the output.
struct Scripted(VecDeque<io::Result<Vec<u8>>>);

impl Read for Scripted {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        match self.0.pop_front() {
            None => Ok(0),
            Some(Err(error)) => Err(error),
            Some(Ok(bytes)) => {
                let length = bytes.len().min(buffer.len());
                buffer[..length].copy_from_slice(&bytes[..length]);
                Ok(length)
            }
        }
    }
}

type Script = Vec<io::Result<Vec<u8>>>;

/// Run the output reader over `script` in a running session; returns the screen and every
/// answer queued for the input.
fn read_script(script: Script) -> (SharedScreen, Vec<Vec<u8>>) {
    read_with_shutdown(script, AtomicBool::new(false))
}

/// Run the output reader over `script` in a session that is stopping.
fn read_script_while_stopping(script: Script) -> (SharedScreen, Vec<Vec<u8>>) {
    read_with_shutdown(script, AtomicBool::new(true))
}

fn read_with_shutdown(script: Script, shutdown: AtomicBool) -> (SharedScreen, Vec<Vec<u8>>) {
    let screen: SharedScreen = Arc::new(Mutex::new(TerminalScreen::new(24, 80).unwrap()));
    let (replies, answers) = std::sync::mpsc::sync_channel(REPLY_CAPACITY);
    let (wake, _woken) = std::sync::mpsc::sync_channel(REPLY_CAPACITY);
    let sinks = OutputSinks {
        screen: screen.clone(),
        shutdown: Arc::new(shutdown),
        replies,
        wake,
    };
    read_output(Box::new(Scripted(script.into())), sinks);
    (screen, answers.try_iter().collect())
}

fn shown_error(screen: &SharedScreen) -> Option<String> {
    lock(screen).snapshot().error
}

#[test]
fn unit_an_interrupted_read_is_retried_and_its_output_kept() {
    let script = vec![
        Err(io::Error::from(io::ErrorKind::Interrupted)),
        Ok(b"kept output".to_vec()),
    ];
    let (screen, _) = read_script(script);
    assert!(lock(&screen).snapshot().text.contains("kept output"));
    assert_eq!(shown_error(&screen), None);
}

#[test]
fn unit_a_closed_pipe_ends_the_output_without_an_error() {
    let script = vec![
        Ok(b"last words".to_vec()),
        Err(io::Error::from(io::ErrorKind::BrokenPipe)),
    ];
    let (screen, _) = read_script(script);
    assert!(lock(&screen).snapshot().text.contains("last words"));
    assert_eq!(shown_error(&screen), None);
}

#[test]
fn unit_an_unexpected_end_of_output_ends_it_without_an_error() {
    let script = vec![Err(io::Error::from(io::ErrorKind::UnexpectedEof))];
    let (screen, _) = read_script(script);
    assert_eq!(shown_error(&screen), None);
}

#[test]
fn unit_a_failed_read_is_shown_on_the_screen() {
    let script = vec![Err(io::Error::other("the device failed"))];
    let (screen, _) = read_script(script);
    assert_eq!(
        shown_error(&screen).as_deref(),
        Some("Cannot read terminal output: the device failed")
    );
}

#[test]
fn unit_a_failed_read_while_the_session_stops_is_not_reported() {
    let script = vec![Err(io::Error::other("the device failed"))];
    let (screen, _) = read_script_while_stopping(script);
    assert_eq!(shown_error(&screen), None);
}

#[cfg(windows)]
#[test]
fn unit_windows_closed_pipe_codes_end_the_output_without_an_error() {
    // ERROR_NO_DATA: the shell closed its end of the pipe.
    let script = vec![Err(io::Error::from_raw_os_error(232))];
    let (screen, _) = read_script(script);
    assert_eq!(shown_error(&screen), None);
}

#[test]
fn unit_a_full_answer_queue_keeps_the_answers_it_has_and_drops_the_rest() {
    let screen: SharedScreen = Arc::new(Mutex::new(TerminalScreen::new(24, 80).unwrap()));
    let (replies, answers) = std::sync::mpsc::sync_channel(1);
    let shutdown = AtomicBool::new(false);
    assert!(send_reply(&replies, b"first".to_vec(), &screen, &shutdown));
    assert!(!send_reply(
        &replies,
        b"second".to_vec(),
        &screen,
        &shutdown
    ));
    assert_eq!(
        answers.try_iter().collect::<Vec<_>>(),
        vec![b"first".to_vec()]
    );
    assert_eq!(shown_error(&screen), None);
}

#[test]
fn unit_an_answer_to_a_session_that_is_stopping_is_dropped_quietly() {
    let screen: SharedScreen = Arc::new(Mutex::new(TerminalScreen::new(24, 80).unwrap()));
    let (replies, answers) = std::sync::mpsc::sync_channel::<Vec<u8>>(1);
    drop(answers);
    let shutdown = AtomicBool::new(true);
    assert!(!send_reply(&replies, b"late".to_vec(), &screen, &shutdown));
    assert_eq!(shown_error(&screen), None);
}

#[test]
fn unit_an_answer_with_no_input_writer_is_reported_on_the_screen() {
    let screen: SharedScreen = Arc::new(Mutex::new(TerminalScreen::new(24, 80).unwrap()));
    let (replies, answers) = std::sync::mpsc::sync_channel::<Vec<u8>>(1);
    drop(answers);
    let shutdown = AtomicBool::new(false);
    assert!(!send_reply(&replies, b"late".to_vec(), &screen, &shutdown));
    assert_eq!(
        shown_error(&screen).as_deref(),
        Some("Cannot answer the shell's terminal query.")
    );
}

#[test]
fn unit_an_empty_answer_is_never_queued() {
    let screen: SharedScreen = Arc::new(Mutex::new(TerminalScreen::new(24, 80).unwrap()));
    let (replies, answers) = std::sync::mpsc::sync_channel(1);
    let shutdown = AtomicBool::new(false);
    assert!(!send_reply(&replies, Vec::new(), &screen, &shutdown));
    assert!(answers.try_recv().is_err());
}
