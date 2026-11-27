// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 13:59:21.911619
//+ Revised: 	2026/11/25 19:51:09.266980
// -----------------------------------------------------------------------------

//! The time of an update check, as the window says it.

use jiff::{Timestamp, ZonedDateTime, tz::TimeZone};
use std::time::{SystemTime, UNIX_EPOCH};

/// Shown for a time that isn't known or can't be told.
pub(super) const NO_CLOCK: &str = "--:--";

/// The time now, in seconds since the Unix epoch.
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

/// `14:02` in the local time zone, with its date when that isn't today's at `now`.
pub fn clock(at: u64, now: u64) -> String {
    clock_in(&TimeZone::system(), at, now)
}

fn clock_in(zone: &TimeZone, at: u64, now: u64) -> String {
    let Some(time) = local_time(zone, at) else {
        return NO_CLOCK.into();
    };
    let today = local_time(zone, now).is_some_and(|now| now.date() == time.date());
    let format = if today { "%H:%M" } else { "%Y-%m-%d %H:%M" };
    time.strftime(format).to_string()
}

fn local_time(zone: &TimeZone, at: u64) -> Option<ZonedDateTime> {
    let seconds = i64::try_from(at).ok()?;
    let time = Timestamp::from_second(seconds).ok()?;
    Some(time.to_zoned_datetime(zone.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_clock_is_hours_and_minutes() {
        let text = clock(now(), now());
        assert_eq!(text.len(), 5, "{text}");
        assert_eq!(&text[2..3], ":");
        assert_eq!(clock(u64::MAX, now()), "--:--");
    }

    #[test]
    fn regression_a_check_on_another_day_says_which() {
        // "Last check at 14:02" read as today's, also for a check of three weeks ago.
        let zone = TimeZone::fixed(jiff::tz::offset(2));
        let at = |text: &str| -> u64 {
            let civil: jiff::civil::DateTime = text.parse().unwrap();
            let seconds = civil.to_zoned_datetime(zone.clone()).unwrap().timestamp();
            seconds.as_second().try_into().unwrap()
        };
        let now = at("2026-11-25T00:30");
        for (checked, shown) in [
            ("2026-11-25T00:10", "00:10"),
            // The same day in UTC, not where the clock is.
            ("2026-11-24T23:50", "2026-11-24 23:50"),
            ("2026-11-04T14:02", "2026-11-04 14:02"),
            ("2025-11-25T00:10", "2025-11-25 00:10"),
        ] {
            assert_eq!(clock_in(&zone, at(checked), now), shown);
        }
    }
}
