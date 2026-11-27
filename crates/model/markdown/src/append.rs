// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 09:27:56.530976
//+ Revised: 	2026/11/23 11:00:23.895025
// -----------------------------------------------------------------------------

//! Parsing text that grows at its end, as an agent's reply does while it streams: only the last
//! two blocks are parsed again, since appended text can change only the block still open at the
//! end and fold it back into the one before. A reply of thousands of lines would otherwise be
//! parsed whole on every chunk.
//!
//! One case reaches further back: a link reference definition appended after a link that uses it.
//! Agents write inline links, so a reply streamed in keeps such a link as plain text until it is
//! next parsed whole (when the conversation is opened again).
//!
//! Doesn't own: walking the parser's events (`parse.rs`).

#[cfg(test)]
mod tests;

use super::{Block, parse::parse_with_starts};
use std::rc::Rc;

/// How many blocks at the end are parsed again when text is appended.
const REPARSED: usize = 2;

/// A source's blocks, and the byte where each top-level block starts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Parsed {
    pub blocks: Rc<[Block]>,
    starts: Rc<[usize]>,
}

impl Parsed {
    /// All of `source`, parsed.
    pub fn new(source: &str) -> Self {
        let (blocks, starts) = parse_with_starts(source);
        Self {
            blocks: blocks.into(),
            starts: starts.into(),
        }
    }

    /// `source`, which was `previous` (parsed as `self`) when this parse was made. When it only
    /// grew at the end, the blocks before the last are kept and the rest is parsed again.
    pub fn grown(&self, previous: &str, source: &str) -> Self {
        // The last block can fold back into the one before it once more text arrives (a
        // half-written table row first reads as a paragraph), so both are parsed again.
        let kept = self.starts.len().saturating_sub(REPARSED);
        let Some(&from) = self.starts.get(kept) else {
            return Self::new(source);
        };
        if !source.starts_with(previous) || !source.is_char_boundary(from) {
            return Self::new(source);
        }
        let (tail, tail_starts) = parse_with_starts(&source[from..]);
        let blocks = self.blocks[..kept].iter().cloned().chain(tail);
        let starts = self.starts[..kept]
            .iter()
            .copied()
            .chain(tail_starts.into_iter().map(|start| start + from));
        Self {
            blocks: blocks.collect(),
            starts: starts.collect(),
        }
    }
}
