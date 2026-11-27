// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 13:42:28.224955
//+ Revised: 	2026/11/24 07:48:13.971187
// -----------------------------------------------------------------------------

//! What each key, and pasted text, sends to the shell.

use orin_terminal::keyboard::{self, CursorKeys, Modifiers, PasteMode};
use proptest::prelude::*;

/// What `key` sends pressed alone, with the arrows in their normal mode.
fn plain(key: &str) -> Option<Vec<u8>> {
    keyboard::encode(key, Modifiers::default(), CursorKeys::Normal)
}

/// What `key` sends with `modifiers` held, with the arrows in their normal mode.
fn held(key: &str, modifiers: Modifiers) -> Option<Vec<u8>> {
    keyboard::encode(key, modifiers, CursorKeys::Normal)
}

const CONTROL: Modifiers = Modifiers {
    control: true,
    alt: false,
    shift: false,
};
const CONTROL_ALT: Modifiers = Modifiers {
    control: true,
    alt: true,
    shift: false,
};
const SHIFT: Modifiers = Modifiers {
    control: false,
    alt: false,
    shift: true,
};

const ALT: Modifiers = Modifiers {
    control: false,
    alt: true,
    shift: false,
};
const ALT_SHIFT: Modifiers = Modifiers {
    control: false,
    alt: true,
    shift: true,
};

#[test]
fn contract_named_keys_send_their_fixed_sequences() {
    for (key, expected) in [
        ("enter", "\r"),
        ("backspace", "\x7f"),
        ("escape", "\x1b"),
        ("tab", "\t"),
        ("home", "\x1b[H"),
        ("end", "\x1b[F"),
        ("delete", "\x1b[3~"),
        ("insert", "\x1b[2~"),
        ("pageup", "\x1b[5~"),
        ("pagedown", "\x1b[6~"),
        ("f1", "\x1bOP"),
        ("f2", "\x1bOQ"),
        ("f3", "\x1bOR"),
        ("f4", "\x1bOS"),
        ("f5", "\x1b[15~"),
        ("f6", "\x1b[17~"),
        ("f7", "\x1b[18~"),
        ("f8", "\x1b[19~"),
        ("f9", "\x1b[20~"),
        ("f10", "\x1b[21~"),
        ("f11", "\x1b[23~"),
        ("f12", "\x1b[24~"),
    ] {
        assert_eq!(plain(key).unwrap(), expected.as_bytes(), "{key}");
    }
}

#[test]
fn contract_arrows_follow_the_cursor_key_mode() {
    for (key, code) in [
        ("up", b'A'),
        ("down", b'B'),
        ("right", b'C'),
        ("left", b'D'),
    ] {
        assert_eq!(plain(key).unwrap(), vec![27, b'[', code]);
        assert_eq!(
            keyboard::encode(key, Modifiers::default(), CursorKeys::Application).unwrap(),
            vec![27, b'O', code]
        );
    }
}

#[test]
fn contract_control_makes_control_codes_and_alt_prefixes_escape() {
    for (key, code) in [("a", 1), ("Z", 26), ("@", 0), (" ", 0), ("?", 127)] {
        assert_eq!(held(key, CONTROL_ALT).unwrap(), vec![27, code], "{key}");
    }
}

#[test]
fn regression_alt_with_a_character_sends_it_after_an_escape() {
    // Alt+B and Alt+F (move by word in a shell) used to send nothing.
    assert_eq!(held("b", ALT).unwrap(), b"\x1bb");
    assert_eq!(held("f", ALT_SHIFT).unwrap(), b"\x1bF");
    assert_eq!(held(".", ALT).unwrap(), b"\x1b.");
    assert!(plain("b").is_none(), "alone it is typed as text");
    assert!(held("b", SHIFT).is_none());
}

#[test]
fn regression_the_space_bar_and_slash_have_control_codes() {
    // GPUI names the space bar "space", which no control code was looked up for.
    assert_eq!(held("space", CONTROL).unwrap(), [0]);
    assert_eq!(held("/", CONTROL).unwrap(), [0x1f]);
    assert!(plain("space").is_none(), "alone it is typed as text");
}

#[test]
fn regression_modifiers_reach_the_named_keys() {
    // Ctrl+← used to send a plain ←, moving one character instead of a word.
    for (key, modifiers, expected) in [
        ("left", CONTROL, "\x1b[1;5D"),
        ("right", ALT, "\x1b[1;3C"),
        ("up", SHIFT, "\x1b[1;2A"),
        ("home", CONTROL, "\x1b[1;5H"),
        ("delete", CONTROL, "\x1b[3;5~"),
        ("f1", SHIFT, "\x1b[1;2P"),
        ("f5", CONTROL_ALT, "\x1b[15;7~"),
        ("backspace", CONTROL, "\x08"),
        ("backspace", ALT, "\x1b\x7f"),
        ("enter", ALT, "\x1b\r"),
    ] {
        assert_eq!(held(key, modifiers).unwrap(), expected.as_bytes(), "{key}");
    }
}

#[test]
fn regression_home_and_end_follow_the_cursor_key_mode() {
    for (key, code) in [("home", b'H'), ("end", b'F')] {
        let sent = keyboard::encode(key, Modifiers::default(), CursorKeys::Application);
        assert_eq!(sent.unwrap(), vec![27, b'O', code]);
    }
}

#[test]
fn contract_shift_tab_sends_back_tab() {
    assert_eq!(held("tab", SHIFT).unwrap(), b"\x1b[Z");
}

#[test]
fn contract_keys_without_a_sequence_send_nothing() {
    assert!(plain("unknown").is_none());
    assert!(held("1", CONTROL).is_none());
}

#[test]
fn contract_paste_drops_escapes_and_brackets_when_asked() {
    // A line feed is Ctrl+J: cmd.exe and PowerShell don't run a pasted line on it.
    assert_eq!(keyboard::paste("a\u{9b}201~b", PasteMode::Plain), b"a201~b");
    assert_eq!(
        keyboard::paste("a\r\nb\rc\x1bd", PasteMode::Plain),
        b"a\rb\rcd"
    );
    assert_eq!(
        keyboard::paste("text", PasteMode::Bracketed),
        b"\x1b[200~text\x1b[201~"
    );
}

proptest! {
    #[test]
    fn property_paste_never_injects_escape_or_line_feed(text in "(?s).*") {
        let bytes = keyboard::paste(&text, PasteMode::Plain);
        prop_assert!(!bytes.contains(&27));
        prop_assert!(!bytes.contains(&b'\n'));
        let mut bracketed = b"\x1b[200~".to_vec();
        bracketed.extend(&bytes);
        bracketed.extend(b"\x1b[201~");
        prop_assert_eq!(keyboard::paste(&text, PasteMode::Bracketed), bracketed);
    }
}
