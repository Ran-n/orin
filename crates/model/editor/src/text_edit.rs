// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/17 22:27:49.559883
//+ Revised: 	2026/11/17 22:27:49.559883
// -----------------------------------------------------------------------------

//! One editing command as one change: the bytes it replaces, what replaces them, and where the
//! selection lands. Every command in `words`, `lines`, `comments`, `pairs` and `find` returns one,
//! so `EditorBuffer::apply` records it as a single undo step.

use std::ops::Range;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextEdit {
    /// The bytes of the old text that change.
    pub range: Range<usize>,
    /// What replaces them.
    pub text: String,
    /// The selection afterwards, in the new text.
    pub selection: Range<usize>,
}

impl TextEdit {
    pub fn new(range: Range<usize>, text: impl Into<String>, selection: Range<usize>) -> Self {
        Self {
            range,
            text: text.into(),
            selection,
        }
    }

    /// The whole new text, for tests and callers that keep no buffer.
    pub fn applied_to(&self, text: &str) -> String {
        let mut changed = text.to_owned();
        changed.replace_range(self.range.clone(), &self.text);
        changed
    }
}
