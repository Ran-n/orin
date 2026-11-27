// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 01:36:44.395317
//+ Revised: 	2026/11/25 19:50:52.459583
// -----------------------------------------------------------------------------

//! Handing events to the engine: `send` waits while the queue is full instead of retrying on a
//! timer, and never waits on an engine that is gone or a session that is stopping.

use super::*;
use crate::engine::Event;
use std::{
    sync::{atomic::AtomicBool, mpsc},
    thread,
    time::Duration,
};

#[test]
fn unit_send_waits_while_the_queue_is_full_and_returns_once_there_is_room() {
    let (sender, receiver) = mpsc::sync_channel(1);
    sender.try_send(Event::Eof).unwrap();
    let waiting = thread::spawn(move || {
        transport::send(&sender, &AtomicBool::new(false), Event::Stop);
    });
    thread::sleep(Duration::from_millis(50));
    assert!(
        !waiting.is_finished(),
        "send returned while the queue was full"
    );
    assert!(matches!(receiver.recv(), Ok(Event::Eof)));
    waiting.join().unwrap();
    assert!(matches!(receiver.recv(), Ok(Event::Stop)));
}

#[test]
fn unit_send_returns_at_once_when_the_engine_is_gone_or_the_session_stops() {
    let (sender, receiver) = mpsc::sync_channel(1);
    sender.try_send(Event::Eof).unwrap();
    let (returned, returns) = mpsc::channel();
    let sending = thread::spawn(move || {
        transport::send(&sender, &AtomicBool::new(true), Event::Stop);
        drop(receiver);
        transport::send(&sender, &AtomicBool::new(false), Event::Stop);
        returned.send(()).unwrap();
    });
    // A send that waits on the full queue would never return.
    returns.recv_timeout(Duration::from_secs(5)).unwrap();
    sending.join().unwrap();
}
