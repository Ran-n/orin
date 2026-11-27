// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/23 16:54:13.675222
//+ Revised: 	2026/11/24 07:47:19.458170
// -----------------------------------------------------------------------------

//! How much of what an agent reports is kept, and cutting the rest with a mark where it was cut.
//! Labels (titles, statuses, names) and tool output are cut; ids and paths, which a cut would turn
//! into different ones, are refused by the code that reads them.
//!
//! Doesn't own: the limits of a whole conversation (`state.rs`).

use crate::model::json_len;
use serde_json::Value;

/// The most of one tool call's shown content, and of each of its raw values, that is kept. A view
/// shows its first lines; the whole output stays with the agent.
pub(crate) const MAX_OUTPUT_BYTES: usize = 16 * 1_024;
/// The longest string kept inside a raw value that is over `MAX_OUTPUT_BYTES`.
const MAX_RAW_STRING_BYTES: usize = 8 * 1_024;
/// The longest title, status, name, or id.
pub(crate) const MAX_LABEL_BYTES: usize = 1_024;
/// The longest path an agent may name.
pub(crate) const MAX_PATH_BYTES: usize = 4_096;
/// What stands where text was cut.
pub(crate) const CUT_MARK: &str = "… (shortened by Orin)";

/// `text`, or its first `limit` bytes (never inside a character) and the mark.
pub(crate) fn shorten(text: &str, limit: usize) -> String {
    if text.len() <= limit {
        return text.to_owned();
    }
    let kept = &text[..text.floor_char_boundary(limit)];
    format!("{kept}{CUT_MARK}")
}

/// A title, status or name as it is kept.
pub(crate) fn label(text: &str) -> String {
    shorten(text, MAX_LABEL_BYTES)
}

/// An id that can be kept whole; one that can't would no longer name the same thing.
pub(crate) fn id_fits(id: &str) -> bool {
    id.len() <= MAX_LABEL_BYTES
}

/// Whether `value` is over what is kept of a raw value.
pub(crate) fn is_oversized(value: &Value) -> bool {
    json_len(value) > MAX_OUTPUT_BYTES
}

/// `value` within `MAX_OUTPUT_BYTES`: its long strings cut first, so its fields can still be read;
/// as cut JSON text when that isn't enough.
pub(crate) fn shorten_value(value: &Value) -> Value {
    if !is_oversized(value) {
        return value.clone();
    }
    let cut = cut_strings(value);
    if is_oversized(&cut) {
        return Value::String(shorten(&cut.to_string(), MAX_RAW_STRING_BYTES));
    }
    cut
}

fn cut_strings(value: &Value) -> Value {
    match value {
        Value::String(text) => Value::String(shorten(text, MAX_RAW_STRING_BYTES)),
        Value::Array(items) => Value::Array(items.iter().map(cut_strings).collect()),
        Value::Object(fields) => Value::Object(
            fields
                .iter()
                .map(|(name, value)| (name.clone(), cut_strings(value)))
                .collect(),
        ),
        other => other.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use serde_json::json;

    #[test]
    fn unit_text_within_the_limit_is_kept_whole_and_longer_text_is_cut_on_a_character() {
        assert_eq!(shorten("abc", 3), "abc");
        // "ñ" is two bytes: the cut at byte 2 would fall inside the second one.
        assert_eq!(shorten("aññ", 2), format!("a{CUT_MARK}"));
        assert!(id_fits(&"x".repeat(MAX_LABEL_BYTES)));
        assert!(!id_fits(&"x".repeat(MAX_LABEL_BYTES + 1)));
    }

    #[test]
    fn unit_a_large_value_keeps_its_fields_and_loses_only_long_strings() {
        let value = json!({"exit_code": 1, "stdout": "x".repeat(MAX_OUTPUT_BYTES)});
        let kept = shorten_value(&value);
        assert_eq!(kept["exit_code"], 1);
        assert!(kept["stdout"].as_str().unwrap().ends_with(CUT_MARK));
        assert!(!is_oversized(&kept));
    }

    #[test]
    fn unit_a_value_of_many_short_strings_becomes_cut_text() {
        let value = json!(vec!["short"; MAX_OUTPUT_BYTES]);
        let kept = shorten_value(&value);
        assert!(kept.as_str().unwrap().ends_with(CUT_MARK));
    }

    proptest! {
        #[test]
        fn property_shortened_text_is_bounded_and_starts_as_the_original(
            text in r"\PC{0,200}", limit in 0usize..64
        ) {
            let kept = shorten(&text, limit);
            prop_assert!(kept.len() <= limit + CUT_MARK.len());
            let body = kept.strip_suffix(CUT_MARK).unwrap_or(&kept);
            prop_assert!(text.starts_with(body));
        }

        #[test]
        fn property_a_kept_value_is_never_far_over_the_limit(
            sizes in prop::collection::vec(0usize..4_000, 0..48)
        ) {
            // Quotes, which JSON writes as two bytes each.
            let lines: Vec<_> = sizes.into_iter().map(|size| "\"".repeat(size)).collect();
            let kept = shorten_value(&json!({ "lines": lines }));
            // Cut JSON text is escaped once more, which at most doubles it.
            prop_assert!(json_len(&kept) <= 2 * MAX_OUTPUT_BYTES);
        }
    }
}
