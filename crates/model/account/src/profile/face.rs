// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 01:52:42.189016
//+ Revised: 	2026/11/30 03:59:38.455981
// -----------------------------------------------------------------------------

//! What stands for the account without a picture: the display name's first letter, on a colour
//! chosen by a hash of the username, so every computer draws the same one.

use unicode_segmentation::UnicodeSegmentation;

/// The longest display name the service takes, in characters after trimming.
pub const MAX_DISPLAY_NAME: usize = 40;

/// What the display name lacks, or `None` when the service would take it. An empty one is fine:
/// it clears the name, and the username shows again.
pub fn display_name_problem(name: &str) -> Option<&'static str> {
    let name = name.trim();
    if name.chars().any(char::is_control) {
        return Some("No control characters");
    }
    (name.chars().count() > MAX_DISPLAY_NAME).then_some("At most 40 characters")
}

/// The name a field's text sends: trimmed, and `None` when empty.
pub fn display_name(text: &str) -> Option<String> {
    let name = text.trim();
    (!name.is_empty()).then(|| name.to_owned())
}

/// The letter drawn: the first character the name shows (a whole emoji or accented letter, never
/// a lone combining mark), in upper case; the username's when the name has none.
pub fn initial(display_name: Option<&str>, username: &str) -> String {
    display_name
        .and_then(first_shown)
        .or_else(|| first_shown(username))
        .unwrap_or_else(|| "?".to_owned())
}

fn first_shown(name: &str) -> Option<String> {
    let grapheme = name
        .graphemes(true)
        .find(|grapheme| !grapheme.trim().is_empty() && !grapheme.starts_with(is_combining))?;
    let upper = grapheme.to_uppercase();
    // "ß" would become "SS": two letters where the circle has room for one.
    if upper.chars().count() > grapheme.chars().count() {
        Some(grapheme.to_owned())
    } else {
        Some(upper)
    }
}

/// A mark that combines with the character before it, which a name can't start with on screen.
fn is_combining(c: char) -> bool {
    matches!(
        c,
        '\u{0300}'..='\u{036F}'
            | '\u{1AB0}'..='\u{1AFF}'
            | '\u{1DC0}'..='\u{1DFF}'
            | '\u{20D0}'..='\u{20FF}'
            | '\u{FE20}'..='\u{FE2F}'
            | '\u{200D}'
    )
}

/// Which of `count` colours stands for `username`: FNV-1a over its bytes, the same everywhere.
pub fn colour_index(username: &str, count: usize) -> usize {
    let hash = username
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
        });
    match u64::try_from(count.max(1)) {
        Ok(count) => usize::try_from(hash % count).unwrap_or(0),
        Err(_) => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::{colour_index, display_name, display_name_problem, initial};

    #[test]
    fn unit_the_letter_is_the_first_shown_character_in_upper_case() {
        assert_eq!(initial(Some("ran hash"), "ran"), "R");
        assert_eq!(initial(None, "orin_user"), "O");
        assert_eq!(initial(Some("  élise"), "x"), "É");
        assert_eq!(initial(Some("ßtraße"), "x"), "ß", "one letter, not SS");
    }

    #[test]
    fn unit_an_emoji_is_drawn_whole() {
        assert_eq!(initial(Some("👩‍💻 Dev"), "x"), "👩‍💻");
        assert_eq!(initial(Some("🇪🇸"), "x"), "🇪🇸");
    }

    #[test]
    fn unit_a_combining_first_character_is_skipped_for_the_letter_it_marks() {
        assert_eq!(initial(Some("\u{301}ana"), "x"), "A");
        assert_eq!(initial(Some("e\u{301}va"), "x"), "E\u{301}");
        assert_eq!(initial(Some("\u{301}"), "zed"), "Z", "the username's then");
        assert_eq!(initial(Some(""), ""), "?");
    }

    #[test]
    fn unit_the_colour_is_the_same_for_a_username_everywhere() {
        assert_eq!(colour_index("orin_user", 6), colour_index("orin_user", 6));
        let spread: std::collections::BTreeSet<usize> =
            ["ana", "bob", "cid", "dan", "eve", "fay", "gus", "hal"]
                .iter()
                .map(|name| colour_index(name, 6))
                .collect();
        assert!(
            spread.len() >= 3,
            "names spread over the colours: {spread:?}"
        );
        assert!(spread.iter().all(|index| *index < 6));
        assert_eq!(colour_index("x", 0), 0);
    }

    #[test]
    fn unit_display_names_follow_the_service_s_rules() {
        assert_eq!(display_name_problem("Ran"), None);
        assert_eq!(display_name_problem(""), None, "empty clears it");
        assert_eq!(
            display_name_problem(&"x".repeat(41)),
            Some("At most 40 characters")
        );
        assert_eq!(
            display_name_problem(&format!("  {}  ", "x".repeat(40))),
            None
        );
        assert_eq!(
            display_name_problem("a\u{7}b"),
            Some("No control characters")
        );
        assert_eq!(display_name("  Ran Hash "), Some("Ran Hash".into()));
        assert_eq!(display_name("   "), None);
    }
}
