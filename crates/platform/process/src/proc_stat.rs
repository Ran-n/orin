// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:56:52.486470
//+ Revised: 	2026/11/25 19:51:01.153552
// -----------------------------------------------------------------------------

//! Reading `/proc/<pid>/stat`, which says whether a Linux process runs and in which session.
//!
//! Compiled for the tests of every system, since only the parsing can go wrong. Doesn't own:
//! finding the processes (`unix/members.rs`).

/// A process that exited and waits to be reaped, or is being removed.
const EXITED: [&str; 3] = ["Z", "X", "x"];

/// What `/proc/<pid>/stat` says about one process.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Stat {
    pub session: i32,
    pub live: bool,
}

/// Parse `pid (name) state ppid pgrp session …`. The name may hold spaces and parentheses, so the
/// fields are counted from the last `)`.
pub(crate) fn parse(stat: &str) -> Option<Stat> {
    let (_, fields) = stat.rsplit_once(')')?;
    let mut fields = fields.split_whitespace();
    let live = !EXITED.contains(&fields.next()?);
    let session = fields.nth(2)?.parse().ok()?;
    Some(Stat { session, live })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_the_session_and_state_are_read_past_a_name_with_parentheses() {
        let running = Stat {
            session: 40,
            live: true,
        };
        assert_eq!(parse("42 (a) b (c)) S 1 42 40 0 -1 41943"), Some(running));
        let exited = Stat {
            session: 40,
            live: false,
        };
        assert_eq!(parse("43 (sleep) Z 42 42 40 0"), Some(exited));
    }

    #[test]
    fn unit_a_truncated_or_foreign_line_is_refused() {
        for stat in ["", "42 (sleep", "42 (sleep) S 1", "42 (sleep) S 1 2 x"] {
            assert_eq!(parse(stat), None, "{stat:?}");
        }
    }
}
