// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 05:41:51.390349
//+ Revised: 	2026/11/30 05:41:51.390349
// -----------------------------------------------------------------------------

//! Ranking mentionable paths against what was typed after `@`: the file name starting with it,
//! then the name containing it, then the path containing it, then its letters in order anywhere
//! in the path. Case is ignored, and ties go to the shorter path.

/// The most paths a ranking returns.
pub const MAX_RANKED: usize = 50;

/// How well a path matches; lower is better.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Tier {
    NameStarts,
    NameContains,
    PathContains,
    InOrder,
}

/// The best `limit` of `paths` for `typed`, as indices, best first; paths that don't match at
/// all are left out.
pub fn ranked(paths: &[String], typed: &str, limit: usize) -> Vec<usize> {
    let typed = typed.to_lowercase();
    let mut scored: Vec<(Tier, usize, usize)> = paths
        .iter()
        .enumerate()
        .filter_map(|(index, path)| {
            tier(&path.to_lowercase(), &typed).map(|tier| (tier, path.len(), index))
        })
        .collect();
    scored.sort_unstable();
    scored
        .into_iter()
        .take(limit)
        .map(|(_, _, index)| index)
        .collect()
}

fn tier(path: &str, typed: &str) -> Option<Tier> {
    let name = name(path);
    if name.starts_with(typed) {
        Some(Tier::NameStarts)
    } else if name.contains(typed) {
        Some(Tier::NameContains)
    } else if path.contains(typed) {
        Some(Tier::PathContains)
    } else {
        in_order(path, typed).then_some(Tier::InOrder)
    }
}

/// The last part of a path; a folder's, without its trailing `/`.
fn name(path: &str) -> &str {
    let path = path.strip_suffix('/').unwrap_or(path);
    path.rsplit('/').next().unwrap_or(path)
}

/// Whether every character of `typed` appears in `path`, in order.
fn in_order(path: &str, typed: &str) -> bool {
    let mut rest = path.chars();
    typed
        .chars()
        .all(|wanted| rest.any(|character| character == wanted))
}

#[cfg(test)]
mod tests;
