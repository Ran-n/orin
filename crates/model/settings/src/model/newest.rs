// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:44.754049
//+ Revised: 	2026/11/24 11:25:44.754049
// -----------------------------------------------------------------------------

//! Keeping a remembered list within its limits by dropping what was added to it longest ago.

/// How much is kept of a list whose newest items are at its back.
pub(super) struct NewestLimit {
    pub count: usize,
    /// What the kept items may take together.
    pub bytes: usize,
}

impl NewestLimit {
    /// Drops the oldest items past the limit, where `size` is what one takes; how many went.
    pub fn apply<T>(&self, items: &mut Vec<T>, size: impl Fn(&T) -> usize) -> usize {
        let mut bytes = 0;
        let kept = items
            .iter()
            .rev()
            .take(self.count)
            .take_while(|item| {
                bytes += size(item);
                bytes <= self.bytes
            })
            .count();
        let excess = items.len() - kept;
        items.drain(..excess);
        excess
    }
}
