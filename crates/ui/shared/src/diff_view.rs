// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 00:13:05.283167
//+ Revised: 	2026/11/18 00:33:55.383398
// -----------------------------------------------------------------------------

//! A diff drawn as VS Code's inline diff: old and new line numbers in two gutters, added and
//! removed lines on their grounds, built only for the rows on screen.

mod list;
mod numbers;
#[cfg(test)]
mod tests;

pub use list::{DiffLine, DiffList, LineKind, split_lines};
