// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 15:13:51.655043
//+ Revised: 	2026/11/25 19:50:55.865384
// -----------------------------------------------------------------------------

//! Native PTY sessions for the developer's own shell commands.

mod cells;
#[cfg(test)]
mod fake_shell;
pub mod keyboard;
mod process_tree;
mod queries;
mod reader;
mod screen;
mod session;
mod shell;
mod worker;

pub use screen::{ScreenRow, ScreenSpan, TerminalScreen, TerminalSnapshot};
pub use session::{MAX_WRITE_BYTES, Session};
