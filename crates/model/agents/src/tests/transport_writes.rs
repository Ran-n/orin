/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 00:52:08.968633
+ Revised: 	2026/12/10 00:57:29.293158
*/

//! What the input pipe does when the adapter has stopped taking messages: the session is told so,
//! once, with the reason to show.

use crate::{engine::Event, transport};
use orin_process::launch;
use std::{
    process::{Command, Stdio},
    sync::{Arc, atomic::AtomicBool, mpsc},
};

/// A shell that exits at once, so its input pipe is closed by the time the test writes to it.
fn exiting_shell() -> Command {
    let mut command = Command::new(launch::shell_program());
    if cfg!(windows) {
        command.args(["/D", "/C", "exit 0"]);
    } else {
        command.args(["-c", "exit 0"]);
    }
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command
}

#[test]
fn regression_a_message_to_an_adapter_that_stopped_ends_the_session_with_a_reason() {
    let mut child = exiting_shell().spawn().unwrap();
    let stdin = child.stdin.take().unwrap();
    child.wait().unwrap();

    let (frames, receiver) = mpsc::sync_channel(1);
    frames.send(serde_json::json!({"id": 1})).unwrap();
    drop(frames);
    let (events, delivered) = mpsc::sync_channel(4);
    transport::write_stdin(stdin, receiver, events, Arc::new(AtomicBool::new(false)));

    let event = delivered.try_recv().expect("the session is told");
    assert!(
        matches!(&event, Event::TransportError(text) if text.contains("stopped accepting messages")),
        "unexpected event"
    );
    assert!(delivered.try_recv().is_err(), "told once");
}
