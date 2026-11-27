// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:50.143880
//+ Revised: 	2026/11/17 22:27:50.143880
// -----------------------------------------------------------------------------

//! The bracket matching the one at the caret, for the box VS Code draws around both.

/// How far the search for a partner goes, in bytes, so a huge unbalanced file stays fast.
const SEARCH_LIMIT: usize = 100_000;

const BRACKETS: [(u8, u8); 3] = [(b'(', b')'), (b'[', b']'), (b'{', b'}')];

/// The byte offsets of the bracket at `position` (or just before it) and its partner, if both
/// exist. The bracket after the caret wins, as in VS Code.
pub fn matching_bracket(text: &str, position: usize) -> Option<(usize, usize)> {
    let bytes = text.as_bytes();
    let candidates = [Some(position), position.checked_sub(1)];
    candidates
        .into_iter()
        .flatten()
        .filter(|at| *at < bytes.len())
        .find_map(|at| partner(bytes, at).map(|other| (at, other)))
}

fn partner(bytes: &[u8], at: usize) -> Option<usize> {
    let byte = bytes[at];
    if let Some((open, close)) = BRACKETS.iter().find(|(open, _)| *open == byte) {
        let end = bytes.len().min(at + SEARCH_LIMIT);
        return scan(
            (at + 1..end).map(|index| (index, bytes[index])),
            *open,
            *close,
        );
    }
    let (open, close) = BRACKETS.iter().find(|(_, close)| *close == byte)?;
    let start = at.saturating_sub(SEARCH_LIMIT);
    scan(
        (start..at).rev().map(|index| (index, bytes[index])),
        *close,
        *open,
    )
}

/// Walk `bytes` from beside a bracket `same`, counting nested ones, to its `other`.
fn scan(bytes: impl Iterator<Item = (usize, u8)>, same: u8, other: u8) -> Option<usize> {
    let mut depth = 0usize;
    for (index, byte) in bytes {
        if byte == same {
            depth += 1;
        } else if byte == other {
            if depth == 0 {
                return Some(index);
            }
            depth -= 1;
        }
    }
    None
}
