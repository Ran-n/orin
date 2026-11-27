// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 02:14:24.248602
//+ Revised: 	2026/11/18 13:04:03.549282
// -----------------------------------------------------------------------------

//! Getting grammars ready before they are needed. A language's regexes compile the first time a
//! line in it is parsed, which takes a tenth to half a second; parsing one short line on a
//! background thread moves that cost off the first file or reply that uses the language. The
//! compiled regexes are shared by every thread.

use super::Highlighter;
use std::time::Instant;

/// Compile the grammars for `languages` (extensions or fence words, such as `rs` or `md`).
/// Unknown languages are skipped.
pub fn warm(languages: &[&str]) {
    for language in languages {
        let Some(mut highlighter) = Highlighter::for_language(language) else {
            tracing::debug!(target: "orin::syntax", language, "no grammar to warm");
            continue;
        };
        let started = Instant::now();
        highlighter.highlight(&["x"], 0);
        tracing::debug!(target: "orin::syntax", language = highlighter.language(),
            elapsed_ms = started.elapsed().as_millis() as u64, "grammar warmed");
    }
}
