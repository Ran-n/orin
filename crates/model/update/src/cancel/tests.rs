// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:49:42.212822
//+ Revised: 	2026/11/24 07:48:14.996910
// -----------------------------------------------------------------------------

//! Tests that a cancel and an install can't both win.

use super::Cancel;
use std::{sync::Arc, thread};

#[test]
fn unit_a_cancel_before_the_install_refuses_the_install() {
    let cancel = Cancel::default();
    assert!(cancel.possible() && !cancel.requested());
    assert!(cancel.request());
    assert!(cancel.requested() && !cancel.possible());
    assert!(
        !cancel.begin_install(),
        "nothing is installed after a cancel"
    );
    assert!(cancel.request(), "asking again changes nothing");
}

#[test]
fn regression_a_cancel_once_installing_is_refused() {
    let cancel = Cancel::default();
    assert!(cancel.begin_install());
    assert!(!cancel.possible(), "Cancel is dimmed while installing");
    assert!(!cancel.request());
    assert!(
        !cancel.requested(),
        "an installed update is not a cancelled one"
    );
}

#[test]
fn regression_exactly_one_of_a_racing_cancel_and_install_wins() {
    for _ in 0..500 {
        let cancel = Arc::new(Cancel::default());
        let other = cancel.clone();
        let cancelled = thread::spawn(move || other.request());
        let installed = cancel.begin_install();
        assert_ne!(cancelled.join().unwrap(), installed);
    }
}
