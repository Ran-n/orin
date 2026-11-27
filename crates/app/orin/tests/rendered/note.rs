// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/26 13:19:39.005443
//+ Revised: 	2026/11/26 15:30:42.640761
// -----------------------------------------------------------------------------

//! A note for whoever runs the suite, written past the test harness: libtest keeps what a passing
//! test prints to itself, so a skip or a leftover process would otherwise go unseen.

use std::io::Write;

/// Write `text` to the error output, as its own line.
pub(crate) fn note(text: &str) {
    if let Err(error) = writeln!(std::io::stderr().lock(), "{text}") {
        // Also called while dropping: a panic there would abort the run, so it is logged instead.
        tracing::error!(%error, note = text, "a note for the run could not be written");
    }
}
