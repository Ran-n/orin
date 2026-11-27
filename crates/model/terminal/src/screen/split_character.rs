// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 17:55:04.733816
//+ Revised: 	2026/11/18 17:55:04.733816
// -----------------------------------------------------------------------------

//! A UTF-8 character cut in two by the end of a read, held back until the rest arrives.
//!
//! `vte` 0.15 (under `vt100` 0.18) mishandles a character split across two reads when an invalid
//! byte follows within its next three bytes: it prints the joined character and skips the valid
//! ones between it and the invalid byte (`advance_partial_utf8` returns the length of every valid
//! byte it copied, not of the one character it printed). Holding the cut-off bytes back means the
//! parser never sees a split character, and the stream it parses is unchanged.

use std::borrow::Cow;

/// The bytes of a character cut off at the end of the previous read; at most three.
#[derive(Default)]
pub(super) struct SplitCharacter {
    held: Vec<u8>,
}

impl SplitCharacter {
    /// What to parse now: the bytes held from the previous read, then `bytes`, without a character
    /// cut off at the end (which is held for the next read).
    pub(super) fn complete<'a>(&mut self, bytes: &'a [u8]) -> Cow<'a, [u8]> {
        if self.held.is_empty() {
            let whole = bytes.len() - incomplete_tail(bytes);
            self.held.extend_from_slice(&bytes[whole..]);
            return Cow::Borrowed(&bytes[..whole]);
        }
        let mut joined = std::mem::take(&mut self.held);
        joined.extend_from_slice(bytes);
        let whole = joined.len() - incomplete_tail(&joined);
        self.held = joined.split_off(whole);
        Cow::Owned(joined)
    }
}

/// How many bytes at the end of `bytes` start a UTF-8 character that isn't complete yet: a lead
/// byte and the continuation bytes after it, fewer than it needs. Invalid bytes are never held.
pub(super) fn incomplete_tail(bytes: &[u8]) -> usize {
    let longest = bytes.len().min(3);
    let Some(length) = (1..=longest).find(|length| !is_continuation(bytes[bytes.len() - length]))
    else {
        return 0;
    };
    match std::str::from_utf8(&bytes[bytes.len() - length..]) {
        Err(error) if error.valid_up_to() == 0 && error.error_len().is_none() => length,
        _ => 0,
    }
}

fn is_continuation(byte: u8) -> bool {
    byte & 0b1100_0000 == 0b1000_0000
}

#[cfg(test)]
mod tests;
