// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 00:13:05.354945
//+ Revised: 	2026/11/24 07:49:05.194913
// -----------------------------------------------------------------------------

//! A hunk of a diff, read by the counts in its header (`@@ -12,4 +12,6 @@`): which of the lines
//! after it belong to it, what each is, and its old and new numbers for the two gutters VS Code's
//! inline diff shows. Counting is what tells a removed line that reads `-- note` (so `--- note` in
//! the diff) from a file's name.

use super::list::LineKind;

/// A line's old and new numbers, where it has them.
pub type Numbers = (Option<u32>, Option<u32>);

/// The lines of one side of a hunk still to come.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Side {
    next: u32,
    left: u32,
}

impl Side {
    /// Read `12,4`, or `12` for one line.
    fn parse(range: &str) -> Option<Self> {
        let (first, count) = range.split_once(',').unwrap_or((range, "1"));
        Some(Self {
            next: first.parse().ok()?,
            left: count.parse().ok()?,
        })
    }

    /// The next line's number.
    fn take(&mut self) -> Option<u32> {
        let number = self.next;
        self.next = self.next.saturating_add(1);
        self.left = self.left.saturating_sub(1);
        Some(number)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hunk {
    old: Side,
    new: Side,
}

impl Hunk {
    /// The hunk `header` starts; `None` when it isn't one this reads (a merge's combined diff).
    pub fn starting(header: &str) -> Option<Self> {
        let mut parts = header.strip_prefix("@@ ")?.split_whitespace();
        Some(Self {
            old: Side::parse(parts.next()?.strip_prefix('-')?)?,
            new: Side::parse(parts.next()?.strip_prefix('+')?)?,
        })
    }

    /// What `line` is within the hunk, and its numbers. `None` when the hunk is over.
    pub fn line(&mut self, line: &str) -> Option<(LineKind, Numbers)> {
        if self.old.left == 0 && self.new.left == 0 {
            return None;
        }
        Some(match line.as_bytes().first() {
            Some(b'+') => (LineKind::Added, (None, self.new.take())),
            Some(b'-') => (LineKind::Removed, (self.old.take(), None)),
            Some(b'\\') => (LineKind::Note, (None, None)),
            Some(b' ') | None => (LineKind::Context, (self.old.take(), self.new.take())),
            // No line of a hunk starts otherwise: the diff was cut short here.
            Some(_) => return None,
        })
    }
}
