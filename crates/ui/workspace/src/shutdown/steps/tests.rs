// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/26 16:19:25.065800
//+ Revised: 	2026/11/26 16:19:25.065800
// -----------------------------------------------------------------------------

//! Quit steps: one shared deadline, and what becomes of a step whose thread can't start.

use super::{Step, Work, run_spawned, run_until};
use std::{
    io,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

fn no_threads(_: String, _: Work) -> io::Result<()> {
    Err(io::Error::other("no threads left"))
}

#[test]
fn regression_a_save_whose_thread_cant_start_still_runs() {
    // Its work was dropped with the thread that couldn't start: the settings went unsaved.
    let (saved, stopped) = (
        Arc::new(AtomicBool::new(false)),
        Arc::new(AtomicBool::new(false)),
    );
    let (save, stop) = (saved.clone(), stopped.clone());
    let steps = vec![
        Step::must_run("save", move || save.store(true, Ordering::Release)),
        Step::new("stop", move || stop.store(true, Ordering::Release)),
    ];
    run_spawned(Instant::now() + LONG, steps, no_threads);
    assert!(saved.load(Ordering::Acquire), "the save ran on this thread");
    assert!(
        !stopped.load(Ordering::Acquire),
        "a stop, which could block, is left out"
    );
}

/// What a step holds, recording whether it was let go.
struct Held(Arc<AtomicBool>);

impl Drop for Held {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Release);
    }
}

#[test]
fn regression_a_skipped_step_is_not_let_go_on_the_quitting_thread() {
    // Its work was dropped here, and with it the shell or agent it held, whose drop stops it
    // and waits seconds: the quit the step was skipped for ran late.
    let dropped = Arc::new(AtomicBool::new(false));
    let held = Held(dropped.clone());
    let steps = vec![Step::new("stop", move || drop(held))];
    run_spawned(Instant::now() + LONG, steps, no_threads);
    assert!(!dropped.load(Ordering::Acquire), "dropped on this thread");
}

/// Long enough that a loaded machine finishing a second after the deadline still tells one
/// shared deadline (`SOON`) from one each (twice `SOON`).
const SOON: Duration = Duration::from_secs(2);
const LONG: Duration = Duration::from_secs(60);

#[test]
fn regression_steps_that_block_share_one_deadline() {
    let (_never, forever) = mpsc::channel::<()>();
    let (_either, blocked) = mpsc::channel::<()>();
    let block = |wait: mpsc::Receiver<()>| move || assert!(wait.recv_timeout(LONG).is_err());
    let steps = vec![
        Step::new("first", block(forever)),
        Step::new("second", block(blocked)),
    ];
    let started = Instant::now();
    run_until(started + SOON, steps);
    assert!(started.elapsed() < SOON * 3 / 2, "{:?}", started.elapsed());
}

#[test]
fn unit_steps_run_at_once_and_a_panic_holds_up_nothing() {
    let (to_second, from_first) = mpsc::channel::<()>();
    let (to_first, from_second) = mpsc::channel::<()>();
    // Each waits for the other, so they only finish when both are running.
    let steps = vec![
        Step::new("first", move || {
            to_second.send(()).expect("the second step is running");
            from_second
                .recv_timeout(LONG)
                .expect("the second step answered");
        }),
        Step::new("second", move || {
            to_first.send(()).expect("the first step is running");
            from_first
                .recv_timeout(LONG)
                .expect("the first step answered");
        }),
        Step::new("broken", || panic!("step failure under test")),
    ];
    let started = Instant::now();
    run_until(started + LONG, steps);
    assert!(started.elapsed() < LONG / 2);
}
