/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 09:39:49.133082
+ Revised: 	2026/12/27 04:03:59.171712
*/

//! When a past session was last active, as its row in the history menu says it: "Just now",
//! "5 min ago", "2 h ago" the same day, "Yesterday", then the date, "24 Nov" (with the year when
//! it isn't this year's).

use crate::{
    formats::{day_and_month, day_month_year},
    texts::dates as texts,
};
use jiff::{Timestamp, ZonedDateTime, tz::TimeZone};

const MINUTE: u64 = 60;
const HOUR: u64 = 60 * MINUTE;

/// The label for `at`, seen at `now`, both in seconds since 1970, in the computer's time zone.
pub fn last_active(at: u64, now: u64) -> String {
    last_active_in(&TimeZone::system(), at, now)
}

fn last_active_in(zone: &TimeZone, at: u64, now: u64) -> String {
    let (Some(then), Some(today)) = (zoned(zone, at), zoned(zone, now)) else {
        return String::new();
    };
    let since = now.saturating_sub(at);
    if then.date() == today.date() || since < HOUR {
        return match since {
            _ if since < MINUTE => texts::just_now().to_owned(),
            _ if since < HOUR => texts::minutes_ago(since / MINUTE),
            _ => texts::hours_ago(since / HOUR),
        };
    }
    if today.date().yesterday().is_ok_and(|day| day == then.date()) {
        return texts::yesterday().to_owned();
    }
    if then.year() == today.year() {
        day_and_month(then.date())
    } else {
        day_month_year(then.date())
    }
}

fn zoned(zone: &TimeZone, at: u64) -> Option<ZonedDateTime> {
    let time = Timestamp::from_second(i64::try_from(at).ok()?).ok()?;
    Some(time.to_zoned_datetime(zone.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use orin_i18n::{Language, within};

    #[test]
    fn unit_recent_times_count_back_and_older_ones_give_the_day() {
        let zone = TimeZone::fixed(jiff::tz::offset(1));
        let at = |text: &str| -> u64 {
            let civil: jiff::civil::DateTime = text.parse().unwrap();
            let zoned = civil.to_zoned_datetime(zone.clone()).unwrap();
            zoned.timestamp().as_second().try_into().unwrap()
        };
        let now = at("2026-11-26T14:00");
        for (then, said) in [
            ("2026-11-26T13:59:30", "Just now"),
            ("2026-11-26T13:55", "5 min ago"),
            ("2026-11-26T12:00", "2 h ago"),
            ("2026-11-26T00:10", "13 h ago"),
            ("2026-11-25T23:30", "Yesterday"),
            ("2026-11-25T08:00", "Yesterday"),
            ("2026-11-24T20:00", "24 Nov"),
            ("2025-11-24T20:00", "24 Nov 2025"),
        ] {
            assert_eq!(last_active_in(&zone, at(then), now), said, "{then}");
        }
        within(Language::Galician, || {
            let said = |then| last_active_in(&zone, at(then), now);
            assert_eq!(said("2026-11-26T13:55"), "Hai 5 min");
            assert_eq!(said("2026-11-24T20:00"), "24 nov");
        });
        assert_eq!(last_active_in(&zone, u64::MAX, now), "");
    }
}
