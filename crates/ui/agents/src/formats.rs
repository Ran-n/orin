/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 04:04:03.668256
+ Revised: 	2026/12/27 04:04:03.668256
*/

//! Dates and numbers as each language writes them: `jiff` names days and months only in English.

use crate::texts::dates as texts;
use jiff::civil::{Date, Weekday};

/// "2 Nov".
pub(crate) fn day_and_month(date: Date) -> String {
    format!("{} {}", date.day(), month(date))
}

/// "2 Nov 2026".
pub(crate) fn day_month_year(date: Date) -> String {
    format!("{} {}", day_and_month(date), date.year())
}

/// "Mon 2 Nov 2026".
pub(crate) fn weekday_and_date(date: Date) -> String {
    format!("{} {}", weekday(date), day_month_year(date))
}

fn weekday(date: Date) -> &'static str {
    match date.weekday() {
        Weekday::Monday => texts::monday(),
        Weekday::Tuesday => texts::tuesday(),
        Weekday::Wednesday => texts::wednesday(),
        Weekday::Thursday => texts::thursday(),
        Weekday::Friday => texts::friday(),
        Weekday::Saturday => texts::saturday(),
        Weekday::Sunday => texts::sunday(),
    }
}

fn month(date: Date) -> &'static str {
    match date.month() {
        1 => texts::january(),
        2 => texts::february(),
        3 => texts::march(),
        4 => texts::april(),
        5 => texts::may(),
        6 => texts::june(),
        7 => texts::july(),
        8 => texts::august(),
        9 => texts::september(),
        10 => texts::october(),
        11 => texts::november(),
        _ => texts::december(),
    }
}

/// `n` with its digits in groups of three: "53,000". Galician puts a space that never breaks a line
/// between them, as a comma there starts the decimals.
pub(crate) fn grouped(n: u64) -> String {
    let separator = match orin_i18n::current() {
        orin_i18n::Language::English => ',',
        orin_i18n::Language::Galician => '\u{a0}',
    };
    let digits = n.to_string();
    let mut text = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            text.push(separator);
        }
        text.push(digit);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::{day_and_month, grouped, weekday_and_date};
    use jiff::civil::date;
    use orin_i18n::{Language, within};

    #[test]
    fn unit_every_day_of_a_year_reads_in_english_as_the_library_writes_it() {
        let first = date(2026, 1, 1);
        for day in first.series(jiff::Span::new().days(1)).take(365) {
            let expected = day.strftime("%a %-d %b %Y").to_string();
            assert_eq!(weekday_and_date(day), expected);
        }
    }

    #[test]
    fn unit_dates_and_numbers_are_written_as_the_language_does() {
        let day = date(2026, 1, 3);
        for (number, written) in [(0, "0"), (999, "999"), (1_000, "1,000")] {
            assert_eq!(grouped(number), written);
        }
        assert_eq!(grouped(1_234_567), "1,234,567");
        within(Language::Galician, || {
            assert_eq!(weekday_and_date(day), "sáb 3 xan 2026");
            assert_eq!(day_and_month(day), "3 xan");
            assert_eq!(grouped(53_000), "53\u{a0}000");
        });
    }
}
