// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 03:04:30.618651
//+ Revised: 	2026/11/29 03:04:30.691796
// -----------------------------------------------------------------------------

//! The lines a call's change removed and added, as an inline diff reads: what stayed, then what
//! went, then what came, in the file's order.
//!
//! A longest-common-subsequence table over the lines between those both texts start and end
//! with. An agent's edit is a few lines, so the table is small; past `MAX_CELLS` the change is shown as every old line removed and every new line
//! added, which is still true, rather than spending the window's frame on it: the conversation
//! works the diff out each time it draws it.

#[cfg(test)]
mod tests;

/// The largest table worked out: 1 MB of counts, about two 500-line texts, well under a
/// millisecond.
const MAX_CELLS: usize = 250_000;

/// How a line of the change reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineChange {
    Kept,
    Removed,
    Added,
}

/// The lines of `old` and `new`, each marked kept, removed or added.
pub fn line_diff<'a>(old: &'a str, new: &'a str) -> Vec<(LineChange, &'a str)> {
    let old: Vec<&str> = lines(old);
    let new: Vec<&str> = lines(new);
    // The lines both texts start and end with are kept as they are, so the table covers only
    // the part that changed: an edit inside a whole file rewritten costs a few cells.
    let head = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
    let tail = old[head..]
        .iter()
        .rev()
        .zip(new[head..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let (old_middle, new_middle) = (&old[head..old.len() - tail], &new[head..new.len() - tail]);
    let kept = |lines: &[&'a str]| lines.iter().map(|line| (LineChange::Kept, *line)).collect();
    let mut diff: Vec<_> = kept(&old[..head]);
    if old_middle.len().saturating_mul(new_middle.len()) > MAX_CELLS {
        diff.extend(replaced(old_middle, new_middle));
    } else {
        let table = common_lengths(old_middle, new_middle);
        diff.extend(walk(old_middle, new_middle, &table));
    }
    diff.extend(kept(&old[old.len() - tail..]));
    diff
}

/// The text's lines; an empty text has none, so a new file reads as only added lines.
fn lines(text: &str) -> Vec<&str> {
    if text.is_empty() {
        Vec::new()
    } else {
        text.lines().collect()
    }
}

fn replaced<'a>(old: &[&'a str], new: &[&'a str]) -> Vec<(LineChange, &'a str)> {
    let removed = old.iter().map(|line| (LineChange::Removed, *line));
    let added = new.iter().map(|line| (LineChange::Added, *line));
    removed.chain(added).collect()
}

/// `table[i][j]`: how many lines `old[i..]` and `new[j..]` have in common, in order.
fn common_lengths(old: &[&str], new: &[&str]) -> Vec<Vec<u32>> {
    let mut table = vec![vec![0u32; new.len() + 1]; old.len() + 1];
    for i in (0..old.len()).rev() {
        for j in (0..new.len()).rev() {
            table[i][j] = if old[i] == new[j] {
                table[i + 1][j + 1] + 1
            } else {
                table[i + 1][j].max(table[i][j + 1])
            };
        }
    }
    table
}

/// Read the table from the top: a common line is kept, otherwise the side that keeps more in
/// common goes on, removals before additions.
fn walk<'a>(old: &[&'a str], new: &[&'a str], table: &[Vec<u32>]) -> Vec<(LineChange, &'a str)> {
    let (mut i, mut j) = (0, 0);
    let mut lines = Vec::with_capacity(old.len() + new.len());
    while i < old.len() || j < new.len() {
        if i < old.len() && j < new.len() && old[i] == new[j] {
            lines.push((LineChange::Kept, old[i]));
            (i, j) = (i + 1, j + 1);
        } else if j == new.len() || (i < old.len() && table[i + 1][j] >= table[i][j + 1]) {
            lines.push((LineChange::Removed, old[i]));
            i += 1;
        } else {
            lines.push((LineChange::Added, new[j]));
            j += 1;
        }
    }
    lines
}
