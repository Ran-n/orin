/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 02:09:10.670317
+ Revised: 	2026/12/27 02:09:10.670317
*/

//! Data written by a newer Orin: a check at once, whatever the settings say, and again until a
//! source answers, because only an update gets the person out of it.

use super::{CheckedUpdate, NewerData, UpdateBar};
use gpui::Context;
use orin_update::check::UpdateStatus;
use std::time::Duration;

const MINUTE: Duration = Duration::from_secs(60);
const HOUR: Duration = Duration::from_secs(60 * 60);

/// 1, 2, 4… minutes after that many failed checks in a row, at most an hour.
fn after_failures(failures: u32) -> Duration {
    let doubled = 2u32.saturating_pow(failures.saturating_sub(1));
    MINUTE.saturating_mul(doubled).min(HOUR)
}

impl UpdateBar {
    /// This run met data a newer Orin wrote. Only the first time does anything.
    pub fn newer_data_met(&mut self, cx: &mut Context<Self>) {
        if self.state.newer_data.is_some() {
            return;
        }
        tracing::info!(target: "orin::update", "Data of a newer Orin was met; checking for an update");
        self.state.newer_data = Some(NewerData::default());
        // An offer hidden earlier is what the person needs now.
        self.state.dismissed = false;
        self.schedule_update_check(Duration::ZERO, cx);
    }

    /// How long until the check after `checked`.
    pub(super) fn interval_after(&mut self, checked: &CheckedUpdate) -> Duration {
        let Some(newer) = &mut self.state.newer_data else {
            return checked.next_interval();
        };
        if checked.failed() {
            newer.failures = newer.failures.saturating_add(1);
            return after_failures(newer.failures);
        }
        newer.failures = 0;
        // It started before the newer data was met, and left the skipped version out.
        if matches!(checked.status, UpdateStatus::Skipped(_)) {
            return Duration::ZERO;
        }
        checked.next_interval()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_failed_checks_wait_twice_as_long_each_time_up_to_an_hour() {
        let minutes: Vec<u64> = (1..=8).map(|n| after_failures(n).as_secs() / 60).collect();
        assert_eq!(minutes, [1, 2, 4, 8, 16, 32, 60, 60]);
        assert_eq!(after_failures(u32::MAX), HOUR);
    }
}
