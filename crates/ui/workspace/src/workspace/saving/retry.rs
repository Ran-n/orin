// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 04:32:49.817952
//+ Revised: 	2026/11/24 04:40:07.606852
// -----------------------------------------------------------------------------

//! How a settings save that the workers refused is retried: after one save delay, and named in
//! the banner only once the refusal has lasted, then cleared when a write reaches the file.

use super::SAVE_DELAY;
use std::time::{Duration, Instant};

/// How long a refusal may last before the banner says the workers are busy.
pub const BUSY_NOTICE_AFTER: Duration = Duration::from_secs(2);

/// The refusals of the save waiting to be written, and the banner they put up.
#[derive(Debug, Default)]
pub struct SaveRetry {
    first_refused: Option<Instant>,
    last_refused: Option<Instant>,
    notice: Option<&'static str>,
}

impl SaveRetry {
    /// The workers refused the save at `now`.
    pub fn refused(&mut self, now: Instant) {
        self.first_refused.get_or_insert(now);
        self.last_refused = Some(now);
    }

    /// The save was taken by the workers, so the refusals are over.
    pub fn accepted(&mut self) {
        self.first_refused = None;
        self.last_refused = None;
    }

    /// Whether the last refusal is too recent to try the save again.
    pub fn waiting(&self, now: Instant) -> bool {
        self.last_refused
            .is_some_and(|at| now.saturating_duration_since(at) < SAVE_DELAY)
    }

    /// Whether the refusals have lasted long enough to be named in the banner.
    pub fn notice_due(&self, now: Instant) -> bool {
        self.first_refused
            .is_some_and(|at| now.saturating_duration_since(at) >= BUSY_NOTICE_AFTER)
    }

    /// Records `message` as shown; `false` when a notice was already up for this save.
    pub fn show_notice(&mut self, message: &'static str) -> bool {
        if self.notice.is_some() {
            return false;
        }
        self.notice = Some(message);
        true
    }

    /// A write reached the file: the refusals end, and the notice shown for them is returned.
    pub fn written(&mut self) -> Option<&'static str> {
        self.accepted();
        self.notice.take()
    }
}

#[cfg(test)]
mod tests {
    use super::{BUSY_NOTICE_AFTER, SaveRetry};
    use crate::workspace::saving::SAVE_DELAY;
    use std::time::Instant;

    #[test]
    fn unit_a_refused_save_waits_one_save_delay_before_it_is_tried_again() {
        let mut retry = SaveRetry::default();
        let start = Instant::now();
        retry.refused(start);
        assert!(retry.waiting(start));
        assert!(retry.waiting(start + SAVE_DELAY / 2));
        assert!(!retry.waiting(start + SAVE_DELAY));
    }

    #[test]
    fn regression_a_busy_notice_waits_for_the_refusal_to_last_and_is_shown_once() {
        let mut retry = SaveRetry::default();
        let start = Instant::now();
        retry.refused(start);
        retry.refused(start + SAVE_DELAY * 4);
        assert!(
            !retry.notice_due(start + SAVE_DELAY * 4),
            "a brief refusal is not shown"
        );
        let later = start + BUSY_NOTICE_AFTER;
        assert!(retry.notice_due(later));
        assert!(retry.show_notice("busy"));
        assert!(!retry.show_notice("busy"), "shown once for this save");
    }

    #[test]
    fn unit_a_written_save_ends_the_refusals_and_returns_the_notice_it_showed() {
        let mut retry = SaveRetry::default();
        let start = Instant::now();
        retry.refused(start);
        assert!(retry.show_notice("busy"));
        assert_eq!(retry.written(), Some("busy"));
        assert!(!retry.waiting(start) && !retry.notice_due(start + BUSY_NOTICE_AFTER));
        assert_eq!(retry.written(), None, "nothing left to clear");
    }
}
