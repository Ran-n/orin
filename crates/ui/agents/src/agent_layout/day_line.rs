/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.318642
+ Revised: 	2026/12/27 04:03:55.446555
*/

//! The line that marks a new day in a conversation: "Today", "Yesterday", or the date as
//! "Tue 24 Nov 2026", centred between two thin rules; and the redraw at local midnight that
//! turns "Today" into "Yesterday".

use crate::{formats::weekday_and_date, texts::dates as texts, theme};
use gpui::{AnyElement, Div, div, prelude::*, px, rgb};
use jiff::{civil::Date, tz::TimeZone};
use std::time::Duration;

/// How a day reads, seen on `today`.
pub fn day_words(day: Date, today: Date) -> String {
    if day == today {
        return texts::today().to_owned();
    }
    if today.yesterday().ok() == Some(day) {
        return texts::yesterday().to_owned();
    }
    weekday_and_date(day)
}

/// Today in the computer's time zone.
pub fn today() -> (Date, TimeZone) {
    let zone = TimeZone::system();
    (
        jiff::Timestamp::now()
            .to_zoned_datetime(zone.clone())
            .date(),
        zone,
    )
}

/// How long until the next local midnight, when the day lines are read again.
pub fn until_midnight() -> Duration {
    let zone = TimeZone::system();
    let now = jiff::Timestamp::now().to_zoned_datetime(zone);
    let next = now
        .date()
        .tomorrow()
        .ok()
        .and_then(|day| day.to_zoned_datetime(now.time_zone().clone()).ok());
    next.and_then(|midnight| {
        Duration::try_from(now.timestamp().duration_until(midnight.timestamp())).ok()
    })
    // A day the zone can't name: look again in an hour.
    .unwrap_or(Duration::from_secs(60 * 60))
}

fn rule() -> Div {
    div().flex_1().h(px(1.)).bg(rgb(theme::colors().border))
}

/// The day line for `day`, seen on `today`.
pub fn day_line(day: Date, today: Date) -> AnyElement {
    theme::row()
        .items_center()
        .gap_2()
        .pt_2()
        .text_size(theme::scaled(theme::TINY_TEXT))
        .text_color(rgb(theme::colors().muted))
        .child(rule())
        .child(day_words(day, today))
        .child(rule())
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::day_words;
    use jiff::civil::date;

    #[test]
    fn unit_today_yesterday_and_an_older_date_read_as_words() {
        let today = date(2026, 11, 25);
        assert_eq!(day_words(today, today), "Today");
        assert_eq!(day_words(date(2026, 11, 24), today), "Yesterday");
        assert_eq!(day_words(date(2026, 11, 2), today), "Mon 2 Nov 2026");
    }
}
