// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 15:28:17.806901
//+ Revised: 	2026/11/18 16:01:18.986654
// -----------------------------------------------------------------------------

//! The shared screen's lock: a panic while it is held must not stop the window from reading it.

use super::*;
use std::sync::{Arc, Mutex};

/// Panic on a thread that holds the screen's lock, so the lock is poisoned.
fn poison(screen: &SharedScreen) {
    let shared = screen.clone();
    let panicking = std::thread::spawn(move || {
        let _held = shared.lock().unwrap();
        panic!("the screen's writer panicked");
    });
    assert!(panicking.join().is_err(), "the writer thread panicked");
}

#[test]
fn unit_a_poisoned_screen_is_recovered_and_the_window_is_told() {
    let screen: SharedScreen = Arc::new(Mutex::new(TerminalScreen::new(24, 80).unwrap()));
    poison(&screen);
    let recovered = lock(&screen);
    assert_eq!(
        recovered.snapshot().error.as_deref(),
        Some("Terminal screen state was interrupted.")
    );
    assert_eq!(recovered.snapshot().rows.len(), 24);
}
