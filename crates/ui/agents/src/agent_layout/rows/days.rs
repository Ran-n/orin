/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.379098
+ Revised: 	2026/12/02 16:35:20.379098
*/

//! Where the day changes in a conversation: a `Row::Day` before the first message of each local
//! day, in the computer's time zone as the message times are. The first message gets one only when
//! it isn't from today; a message without a known time (a replayed one) gets none and doesn't
//! change the day.

use super::Row;
use jiff::{Timestamp, civil::Date, tz::TimeZone};
use orin_agents::AgentSnapshot;
use std::time::SystemTime;

/// The local date of `at` in `zone`.
pub fn local_date(at: SystemTime, zone: &TimeZone) -> Option<Date> {
    let timestamp = Timestamp::try_from(at).ok()?;
    Some(timestamp.to_zoned_datetime(zone.clone()).date())
}

/// `rows` with a day row before each user message that starts a new day, read in `zone` with
/// `today` as the day the clock is on.
pub fn day_rows(
    rows: Vec<Row>,
    snapshot: &AgentSnapshot,
    (today, zone): (Date, &TimeZone),
) -> Vec<Row> {
    let mut shown = Vec::with_capacity(rows.len() + 1);
    let mut day: Option<Date> = None;
    for row in rows {
        if let Row::User(index) = row {
            let sent = snapshot
                .messages
                .get(index)
                .and_then(|message| message.started);
            if let Some(date) = sent.and_then(|at| local_date(at, zone)) {
                let first_today = day.is_none() && date == today;
                if day != Some(date) && !first_today {
                    shown.push(Row::Day(index));
                }
                day = Some(date);
            }
        }
        shown.push(row);
    }
    shown
}

#[cfg(test)]
mod tests {
    use super::day_rows;
    use crate::agent_layout::rows::Row;
    use jiff::{civil::date, tz::TimeZone};
    use orin_agents::{AgentMessage, AgentSnapshot, MessageRole, Provider};
    use std::{sync::Arc, time::SystemTime};

    /// A user message sent at `at` (seconds since 1970), or with no known time.
    fn message(at: Option<u64>) -> Arc<AgentMessage> {
        let mut said = AgentMessage::new(MessageRole::User, "hi");
        said.started = at.map(|secs| SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(secs));
        Arc::new(said)
    }

    /// Noon UTC on Tuesday 24 November 2026, and on the next day.
    const FIRST_DAY_NOON: u64 = 1_795_521_600;
    const NEXT_DAY_NOON: u64 = FIRST_DAY_NOON + 86_400;

    fn rows_of(times: &[Option<u64>], today: jiff::civil::Date) -> Vec<Row> {
        let mut snapshot = AgentSnapshot::new(Provider::Claude);
        snapshot.messages = times.iter().map(|at| message(*at)).collect();
        let rows = (0..times.len()).map(Row::User).collect();
        day_rows(rows, &snapshot, (today, &TimeZone::UTC))
    }

    #[test]
    fn unit_a_day_row_comes_before_the_first_message_of_each_day() {
        let rows = rows_of(
            &[
                Some(FIRST_DAY_NOON),
                Some(FIRST_DAY_NOON + 60),
                Some(NEXT_DAY_NOON),
            ],
            date(2026, 11, 25),
        );
        assert_eq!(
            rows,
            vec![
                Row::Day(0),
                Row::User(0),
                Row::User(1),
                Row::Day(2),
                Row::User(2)
            ]
        );
    }

    #[test]
    fn unit_a_first_message_from_today_has_no_day_row() {
        let rows = rows_of(&[Some(NEXT_DAY_NOON)], date(2026, 11, 25));
        assert_eq!(rows, vec![Row::User(0)]);
    }

    #[test]
    fn unit_untimed_messages_get_none_and_keep_the_day() {
        let rows = rows_of(
            &[Some(FIRST_DAY_NOON), None, Some(FIRST_DAY_NOON + 60)],
            date(2026, 11, 25),
        );
        assert_eq!(
            rows,
            vec![Row::Day(0), Row::User(0), Row::User(1), Row::User(2)]
        );
    }
}
