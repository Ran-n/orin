// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 03:04:35.027609
//+ Revised: 	2026/11/29 03:04:35.099529
// -----------------------------------------------------------------------------

//! What a tool call is called on its line: the tool's name, what it worked on, and whether its
//! details show before they are clicked.

use orin_agents::ToolCall;

/// The kinds whose details stay folded until clicked: they only look, so their output is long and
/// rarely read.
const QUIET_KINDS: [&str; 4] = ["read", "search", "fetch", "think"];

/// Whether `call`'s IN and OUT (or diff) show without a click.
pub fn opens_by_default(call: &ToolCall) -> bool {
    !QUIET_KINDS.contains(&call.kind.as_str())
}

/// The title, less a first word that only repeats the tool's name ("Read src/a.rs" → "src/a.rs").
pub fn title_after_kind(call: &ToolCall) -> String {
    let title = call.title.trim();
    let kind = call_kind(call);
    match title.split_once(char::is_whitespace) {
        Some((first, rest)) if first.eq_ignore_ascii_case(&kind) => rest.trim().to_owned(),
        _ => title.to_owned(),
    }
}

/// The word shown in bold: the call's kind, or the first word of its title when it has none.
pub fn call_kind(call: &ToolCall) -> String {
    let word = if call.kind.is_empty() {
        call.title.split_whitespace().next().unwrap_or("Tool")
    } else {
        &call.kind
    };
    let mut chars = word.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}
