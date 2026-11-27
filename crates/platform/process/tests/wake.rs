// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 01:36:44.243408
//+ Revised: 	2026/11/25 19:51:02.495402
// -----------------------------------------------------------------------------

//! The wake signal: one waiting window wakes per burst of news, and nothing breaks without one.
//! One test, because the listener is shared by the whole process.

use orin_process::wake;
use std::{
    thread,
    time::{Duration, Instant},
};

#[test]
fn unit_signals_wake_one_waiting_listener_once_and_need_no_listener() {
    // Before anyone listens, a signal is a no-op.
    wake::signal();

    let receiver = wake::listen();
    let waiting = thread::spawn(move || {
        let started = Instant::now();
        futures::executor::block_on(receiver.recv()).unwrap();
        (started.elapsed(), receiver)
    });
    thread::sleep(Duration::from_millis(30));
    wake::signal();
    let (waited, receiver) = waiting.join().unwrap();
    assert!(
        waited >= Duration::from_millis(20),
        "woke before the signal"
    );

    for _ in 0..5 {
        wake::signal();
    }
    assert!(receiver.try_recv().is_ok(), "a burst wakes the listener");
    assert!(receiver.try_recv().is_err(), "a burst wakes it only once");

    drop(receiver);
    wake::signal();
}
