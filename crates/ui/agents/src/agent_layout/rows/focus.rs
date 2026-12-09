/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.411271
+ Revised: 	2026/12/02 16:35:20.411271
*/

//! The focus view's rows: the user's messages, the agent's replies and what needs the user (the
//! changed files), with each turn's steps (tool calls, reasoning, notices) folded into one
//! `Row::Steps` line where they began, unless that turn's steps are opened.

use super::Row;
use crate::agent_layout::steps_line::steps_key;
use std::collections::HashSet;

/// The turn that the rows before the first message belong to.
pub const BEFORE_FIRST: usize = usize::MAX;

/// How many steps `row` stands for: each call, each reasoning and each notice.
fn steps_in(row: &Row) -> Option<usize> {
    match row {
        Row::Tools { calls, .. } => Some(calls.len()),
        Row::Thought(_) => Some(1),
        Row::Notice(_) => Some(1),
        _ => None,
    }
}

/// `full`, the rows of the full view, with each turn's steps folded into one line; a turn whose
/// key is in `open` keeps its steps under the line.
pub fn focus_rows(full: Vec<Row>, open: &HashSet<String>) -> Vec<Row> {
    let mut shown = Vec::with_capacity(full.len());
    let mut turn = BEFORE_FIRST;
    // Where the current turn's line sits in `shown`, once it has one.
    let mut line: Option<usize> = None;
    for row in full {
        if let Row::User(message) = row {
            turn = message;
            line = None;
            shown.push(row);
            continue;
        }
        let Some(steps) = steps_in(&row) else {
            shown.push(row);
            continue;
        };
        let at = *line.get_or_insert_with(|| {
            shown.push(Row::Steps { turn, count: 0 });
            shown.len() - 1
        });
        if let Row::Steps { count, .. } = &mut shown[at] {
            *count += steps;
        }
        if open.contains(&steps_key(turn)) {
            shown.push(row);
        }
    }
    shown
}

#[cfg(test)]
mod tests {
    use super::{BEFORE_FIRST, focus_rows};
    use crate::agent_layout::{rows::Row, steps_line::steps_key};
    use std::collections::HashSet;

    fn reply(message: usize) -> Row {
        Row::Reply { message, block: 0 }
    }

    fn tools(after: usize, calls: std::ops::Range<usize>) -> Row {
        Row::Tools { after, calls }
    }

    /// Two turns: the first with three calls and reasoning, the second with no steps.
    fn full() -> Vec<Row> {
        vec![
            Row::User(0),
            Row::Thought(1),
            tools(1, 0..2),
            tools(1, 2..3),
            reply(2),
            Row::User(3),
            reply(4),
            Row::Changed,
        ]
    }

    #[test]
    fn unit_focus_keeps_messages_and_replies_with_one_steps_row_per_turn() {
        let shown = focus_rows(full(), &HashSet::new());
        assert_eq!(
            shown,
            vec![
                Row::User(0),
                Row::Steps { turn: 0, count: 4 },
                reply(2),
                Row::User(3),
                reply(4),
                Row::Changed,
            ]
        );
    }

    #[test]
    fn unit_an_opened_turn_shows_its_steps_under_the_line() {
        let open = HashSet::from([steps_key(0)]);
        let shown = focus_rows(full(), &open);
        assert_eq!(
            &shown[1..5],
            &[
                Row::Steps { turn: 0, count: 4 },
                Row::Thought(1),
                tools(1, 0..2),
                tools(1, 2..3),
            ]
        );
    }

    #[test]
    fn unit_steps_before_the_first_message_have_a_turn_of_their_own() {
        let shown = focus_rows(vec![Row::Notice(0), Row::User(1)], &HashSet::new());
        assert_eq!(
            shown,
            vec![
                Row::Steps {
                    turn: BEFORE_FIRST,
                    count: 1
                },
                Row::User(1),
            ]
        );
    }
}
