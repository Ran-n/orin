// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 02:30:19.610677
//+ Revised: 	2026/11/26 10:09:43.827295
// -----------------------------------------------------------------------------

//! Text helpers shared by the summaries: the first meaningful line of a text, cut to a limit.

/// The first non-blank line of `text`, trimmed, cut to `limit` characters with "…".
pub(crate) fn first_line(text: &str, limit: usize) -> String {
    let line = text
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or_default();
    // The character count stops past the limit, however long the line.
    if line.char_indices().nth(limit).is_none() {
        return line.to_owned();
    }
    let kept: String = line.chars().take(limit.saturating_sub(1)).collect();
    format!("{}…", kept.trim_end())
}
