// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 00:13:04.763520
//+ Revised: 	2026/11/29 03:04:34.636467
// -----------------------------------------------------------------------------

//! The conversation as a timeline, as Claude Code draws it in VS Code: each step of the agent is a
//! row on a thin rail with a status dot, and the user's message is a full-width box with the time
//! it was sent above it.

use crate::{agent_details::tool_text::Fold, theme};
use gpui::{AnyElement, Div, div, prelude::*, px, rgb};
use std::time::SystemTime;

const DOT: f32 = 7.0;
/// Where a row's content starts, right of the rail and its dot.
const RAIL_INDENT: f32 = 18.0;
/// The dot's top, so it sits on the first line of the row's text.
const DOT_TOP: f32 = 6.0;
const USER_RADIUS: f32 = 6.0;

/// One step on the rail: `dot` in its colour (none for a row that continues the step above).
pub fn timeline_row(dot: Option<u32>, content: impl IntoElement) -> Div {
    div()
        .relative()
        .flex_shrink_0()
        .pl(theme::scaled(RAIL_INDENT))
        .child(rail())
        .children(dot.map(dot_mark))
        .child(content)
}

/// The thin line the row's dot sits on, running the full height of the row.
fn rail() -> Div {
    div()
        .absolute()
        .top_0()
        .bottom_0()
        .left(theme::scaled((DOT - 1.) / 2.))
        .w(px(1.))
        .bg(rgb(theme::colors().border))
}

fn dot_mark(color: u32) -> Div {
    div()
        .absolute()
        .left_0()
        .top(theme::scaled(DOT_TOP))
        .size(theme::scaled(DOT))
        .rounded_full()
        .bg(rgb(color))
}

/// Something Orin says about the session: across the conversation, between two thin lines, so it
/// reads as neither the user's nor the agent's words.
pub fn notice(text: &str) -> AnyElement {
    let colors = theme::colors();
    div()
        .w_full()
        .mt_2()
        .py_1()
        .border_t_1()
        .border_b_1()
        .border_color(rgb(colors.border))
        .text_size(theme::scaled(theme::SMALL_TEXT))
        .text_color(rgb(colors.warning))
        .whitespace_normal()
        .child(text.to_owned())
        .into_any_element()
}

/// The lines of the user's message shown until "Show more" is pressed, as the extension for
/// VS Code cuts a long message.
pub const USER_LINES: usize = 8;
/// So many characters stand for the same height when the lines are long and wrap.
const USER_CHARS: usize = 800;

/// What of the user's message `text` shows: all of it when expanded, otherwise its first
/// `USER_LINES` lines up to `USER_CHARS`; and whether anything is left out.
pub fn shown_message(text: &str, fold: Fold) -> (String, bool) {
    if fold == Fold::Expanded {
        return (text.to_owned(), false);
    }
    let lines: Vec<&str> = text.lines().take(USER_LINES + 1).collect();
    let mut shown = lines[..lines.len().min(USER_LINES)].join("\n");
    let mut cut = lines.len() > USER_LINES;
    if let Some((end, _)) = shown.char_indices().nth(USER_CHARS) {
        shown.truncate(end);
        cut = true;
    }
    if cut {
        shown.push('…');
    }
    (shown, cut)
}

/// The user's message: a full-width box with the time it was sent, right-aligned above it, and
/// under its text what goes with it (its images, "Show more").
pub fn user_box(
    text: &str,
    sent: Option<SystemTime>,
    below: impl IntoIterator<Item = AnyElement>,
) -> AnyElement {
    theme::column()
        .flex_shrink_0()
        .mt_2()
        .gap_1()
        .children(sent_time(sent))
        .child(message_box(text).children(below))
        .into_any_element()
}

/// The send time, right-aligned, when the sending moment is known and has a clock reading.
fn sent_time(sent: Option<SystemTime>) -> Option<Div> {
    let time = sent.and_then(local_time)?;
    Some(
        div()
            .flex()
            .justify_end()
            .text_size(theme::scaled(theme::TINY_TEXT))
            .text_color(rgb(theme::colors().muted))
            .child(time),
    )
}

fn message_box(text: &str) -> Div {
    let colors = theme::colors();
    div()
        .w_full()
        .px_3()
        .py_2()
        .rounded(theme::scaled(USER_RADIUS))
        .border_1()
        .border_color(rgb(colors.border))
        .bg(rgb(colors.raised))
        .whitespace_normal()
        .child(text.to_owned())
}

/// "8:44 AM" in the computer's time zone.
pub fn local_time(at: SystemTime) -> Option<String> {
    let timestamp = jiff::Timestamp::try_from(at).ok()?;
    let zoned = timestamp.to_zoned_datetime(jiff::tz::TimeZone::system());
    Some(zoned.strftime("%-I:%M %p").to_string())
}

#[cfg(test)]
mod tests {
    use super::{USER_LINES, local_time, shown_message};
    use crate::agent_details::tool_text::Fold;
    use std::time::{Duration, SystemTime};

    #[test]
    fn unit_a_message_past_eight_lines_is_cut_until_opened() {
        let long = (1..=9)
            .map(|line| line.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        let (shown, cut) = shown_message(&long, Fold::Collapsed);
        assert!(cut);
        assert_eq!(shown.lines().count(), USER_LINES);
        assert!(shown.ends_with("8…"), "{shown}");
        assert_eq!(shown_message(&long, Fold::Expanded), (long.clone(), false));
    }

    #[test]
    fn unit_a_short_message_is_shown_whole() {
        let three = "a\nb\nc";
        assert_eq!(
            shown_message(three, Fold::Collapsed),
            (three.to_owned(), false)
        );
        let eight = ["x"; 8].join("\n");
        assert_eq!(
            shown_message(&eight, Fold::Collapsed),
            (eight.clone(), false)
        );
    }

    #[test]
    fn unit_one_very_long_line_is_cut_too() {
        let line = "word ".repeat(400);
        let (shown, cut) = shown_message(&line, Fold::Collapsed);
        assert!(cut && shown.chars().count() == 801, "{}", shown.len());
    }

    #[test]
    fn unit_local_time_reads_like_a_clock() {
        let shown =
            local_time(SystemTime::UNIX_EPOCH + Duration::from_secs(1_795_000_000)).unwrap();
        let (clock, half) = shown.split_once(' ').unwrap();
        assert!(half == "AM" || half == "PM", "{shown}");
        let (hour, minute) = clock.split_once(':').unwrap();
        assert!((1..=12).contains(&hour.parse::<u8>().unwrap()), "{shown}");
        assert_eq!(minute.len(), 2, "{shown}");
    }
}
