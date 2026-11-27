// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 09:27:57.500478
//+ Revised: 	2026/11/23 09:27:57.500478
// -----------------------------------------------------------------------------

//! Redraws for new text wait until a frame has passed since the last one.

use super::{FRAME, wait_before};
use std::time::{Duration, Instant};

#[test]
fn unit_the_first_redraw_and_one_after_a_frame_draw_at_once() {
    let now = Instant::now();
    assert_eq!(wait_before(None, now), None);
    assert_eq!(wait_before(Some(now - FRAME), now), None);
    assert_eq!(wait_before(Some(now - FRAME * 3), now), None);
}

#[test]
fn unit_a_redraw_within_a_frame_waits_for_the_rest_of_it() {
    let now = Instant::now();
    let last = now - Duration::from_millis(10);
    assert_eq!(
        wait_before(Some(last), now),
        Some(FRAME - Duration::from_millis(10))
    );
}
