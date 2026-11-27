// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:46.894741
//+ Revised: 	2026/11/25 19:51:01.490052
// -----------------------------------------------------------------------------

//! Expanding `%NAME%` references the way the Windows environment does.

/// How deep variables that refer to other variables are followed.
const MAX_PASSES: usize = 4;

pub(super) fn expand_environment(text: &str, lookup: impl Fn(&str) -> Option<String>) -> String {
    let mut expanded = text.to_owned();
    for _ in 0..MAX_PASSES {
        let next = expand_once(&expanded, &lookup);
        if next == expanded {
            break;
        }
        expanded = next;
    }
    expanded
}

/// Replace each `%NAME%` that `lookup` knows; unknown names and a lone `%` stay as written.
fn expand_once(text: &str, lookup: &impl Fn(&str) -> Option<String>) -> String {
    let mut expanded = String::new();
    let mut remaining = text;
    while let Some(start) = remaining.find('%') {
        expanded.push_str(&remaining[..start]);
        remaining = &remaining[start + 1..];
        let Some(end) = remaining.find('%') else {
            expanded.push('%');
            break;
        };
        push_reference(&mut expanded, &remaining[..end], lookup);
        remaining = &remaining[end + 1..];
    }
    expanded.push_str(remaining);
    expanded
}

/// The value of `%name%`, or the reference as written when `lookup` doesn't know the name.
fn push_reference(expanded: &mut String, name: &str, lookup: &impl Fn(&str) -> Option<String>) {
    match lookup(name) {
        Some(value) => expanded.push_str(&value),
        None => {
            expanded.push('%');
            expanded.push_str(name);
            expanded.push('%');
        }
    }
}
