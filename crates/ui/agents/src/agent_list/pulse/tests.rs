// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 09:27:57.143717
//+ Revised: 	2026/11/23 09:27:57.143717
// -----------------------------------------------------------------------------

//! The stepped pulse: dim to bright and back over one cycle, in held steps.

use super::{CYCLE, DIMMEST, opacity, step};
use std::time::Duration;

#[test]
fn unit_the_pulse_starts_dim_peaks_halfway_and_repeats() {
    assert!((opacity(Duration::ZERO) - DIMMEST).abs() < f32::EPSILON);
    assert!((opacity(CYCLE / 2) - 1.0).abs() < f32::EPSILON);
    assert_eq!(
        opacity(CYCLE + step()),
        opacity(step()),
        "the next cycle repeats"
    );
}

#[test]
fn unit_each_step_is_held_until_the_next() {
    let early = opacity(step());
    let late = opacity(step() * 2 - Duration::from_millis(1));
    assert_eq!(
        early, late,
        "no change inside a step, so no frame is needed"
    );
    assert!(
        opacity(step() * 2) > early,
        "the next step is brighter on the way up"
    );
}

#[test]
fn unit_every_step_stays_between_dim_and_full() {
    for index in 0..16 {
        let value = opacity(step() * index);
        assert!((DIMMEST..=1.0).contains(&value), "step {index}: {value}");
    }
}

#[test]
fn unit_the_pulse_asks_for_a_frame_only_when_nothing_else_draws_soon() {
    use super::{BUSY, redrawn_anyway};
    use std::time::Instant;
    let now = Instant::now();
    assert!(!redrawn_anyway(None, now), "never drawn: ask");
    assert!(
        redrawn_anyway(Some(now - Duration::from_millis(10)), now),
        "a stream is drawing"
    );
    assert!(!redrawn_anyway(Some(now - BUSY), now), "idle window: ask");
}
