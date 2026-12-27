/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 03:04:35.027609
+ Revised: 	2026/12/27 04:03:56.910966
*/

//! What a tool call is called on its line: the tool's name, what it worked on, and whether its
//! details show before they are clicked.

use crate::texts::tools as texts;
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
    match title.split_once(char::is_whitespace) {
        Some((first, rest)) if first.eq_ignore_ascii_case(own_kind(call)) => rest.trim().to_owned(),
        _ => title.to_owned(),
    }
}

/// The call's kind as the agent sent it, or the first word of its title when it has none; empty when
/// it has no title either.
fn own_kind(call: &ToolCall) -> &str {
    if call.kind.is_empty() {
        call.title.split_whitespace().next().unwrap_or_default()
    } else {
        &call.kind
    }
}

/// The word shown in bold: the call's kind in the language in use, or as the agent wrote it when it
/// isn't one of ACP's.
pub fn call_kind(call: &ToolCall) -> String {
    let known = match own_kind(call) {
        "" => texts::tool(),
        "read" => texts::read(),
        "edit" => texts::edit(),
        "delete" => texts::delete(),
        "move" => texts::r#move(),
        "search" => texts::search(),
        "execute" => texts::execute(),
        "think" => texts::think(),
        "fetch" => texts::fetch(),
        "switch_mode" => texts::switch_mode(),
        "other" => texts::other(),
        word => return capitalized(word),
    };
    known.to_owned()
}

fn capitalized(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}
