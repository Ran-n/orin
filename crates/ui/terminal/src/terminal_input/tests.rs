// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:48.566384
//+ Revised: 	2026/11/24 11:25:48.566384
// -----------------------------------------------------------------------------

//! Which keys the window keeps, types or scrolls with, apart from any shell.

use super::{HistoryPage, belongs_to_the_system, typed_with_altgr, types_characters_with_alt};
use gpui::{Keystroke, Modifiers};

#[test]
fn regression_the_system_keeps_its_own_alt_keys() {
    // The terminal sent Alt+F4 to the shell, so the window didn't close.
    for key in ["f4", "space"] {
        assert_eq!(
            belongs_to_the_system(key, Modifiers::alt()),
            cfg!(windows),
            "{key}"
        );
        assert!(!belongs_to_the_system(key, Modifiers::default()), "{key}");
    }
    assert!(!belongs_to_the_system("f5", Modifiers::alt()));
}

#[test]
fn regression_a_character_typed_with_altgr_is_typed_not_sent_as_a_control_code() {
    let mut altgr = Keystroke {
        modifiers: Modifiers {
            control: true,
            alt: true,
            ..Modifiers::default()
        },
        key: "q".into(),
        key_char: Some("@".into()),
    };
    assert_eq!(typed_with_altgr(&altgr), cfg!(windows));
    altgr.key_char = None;
    assert!(!typed_with_altgr(&altgr), "Ctrl+Alt+Q types nothing");
    altgr.key_char = Some("q".into());
    altgr.modifiers.alt = false;
    assert!(!typed_with_altgr(&altgr), "Ctrl+Q is the shell's");
}

#[test]
fn unit_option_types_characters_only_on_macos() {
    assert_eq!(types_characters_with_alt("l"), cfg!(target_os = "macos"));
    assert!(!types_characters_with_alt("left"));
}

#[test]
fn unit_only_the_page_keys_scroll_the_history() {
    assert_eq!(HistoryPage::for_key("pageup"), Some(HistoryPage::Up));
    assert_eq!(HistoryPage::for_key("pagedown"), Some(HistoryPage::Down));
    assert_eq!(HistoryPage::for_key("up"), None);
}

#[test]
fn unit_a_page_up_scrolls_back_and_a_page_down_forward() {
    assert_eq!(HistoryPage::Up.lines(), 12);
    assert_eq!(HistoryPage::Down.lines(), -12);
}
