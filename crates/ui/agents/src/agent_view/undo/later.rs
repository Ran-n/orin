/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 04:27:13.844826
+ Revised: 	2026/12/02 16:35:29.483443
*/

//! Whether a later change by the agent touched the text a change wrote: undoing the earlier one
//! first would lose the later one's work, or not find its own text at all.

use super::{ChangeKey, Decisions, changes};
use orin_agents::AgentSnapshot;
use std::path::Path;

pub const LATER: &str = "A later change touches the same lines: reject it first";

/// Whether a change after `key` to the same file, not itself rejected, replaced text that `key`
/// wrote, or wrote over text inside it.
pub fn touched_later(snapshot: &AgentSnapshot, key: &ChangeKey, decisions: &Decisions) -> bool {
    let mut all = changes(snapshot);
    let Some((_, target)) = all.by_ref().find(|(each, _)| each == key) else {
        return false;
    };
    all.filter(|(later, diff)| {
        Path::new(&diff.path) == Path::new(&target.path) && !decisions.is_rejected(later)
    })
    .any(|(_, diff)| overlaps(&target.new_text, &diff.old_text))
}

/// Whether `written` and the text a later change replaced share text, as far as one holds the
/// other.
fn overlaps(written: &str, replaced_later: &str) -> bool {
    !written.is_empty()
        && !replaced_later.is_empty()
        && (replaced_later.contains(written) || written.contains(replaced_later))
}
