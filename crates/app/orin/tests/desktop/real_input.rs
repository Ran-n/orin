// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/24 11:25:43.270790
//+ Revised: 	2026/11/24 11:25:43.270790
// -----------------------------------------------------------------------------

//! The opt-in group that takes over the real mouse and keyboard, for what only they can prove. It
//! needs `ORIN_REAL_INPUT=1` as well as `--ignored`; without it each test says so and passes.

use crate::rendered::real_input::asked_for;
use anyhow::Result;
use std::ffi::OsStr;

#[test]
fn unit_the_real_input_is_only_taken_when_asked_for() {
    assert!(asked_for(Some(OsStr::new("1"))));
    for other in [None, Some(OsStr::new("")), Some(OsStr::new("0"))] {
        assert!(!asked_for(other), "{other:?}");
    }
}

/// Windows' move loop follows the real cursor, which a posted message doesn't move.
#[test]
#[ignore = "takes over the real mouse and keyboard; set ORIN_REAL_INPUT=1"]
fn desktop_real_title_bar_drag() -> Result<()> {
    crate::rendered::real_flow::the_title_bar_moves_the_window_and_it_is_remembered()
}

/// Windows' size loop follows the real cursor, which a posted message doesn't move.
#[test]
#[ignore = "takes over the real mouse and keyboard; set ORIN_REAL_INPUT=1"]
fn desktop_real_border_resize() -> Result<()> {
    crate::rendered::real_flow::the_border_resizes_the_window()
}

/// The modifiers are read from the keyboard's state, which a posted key doesn't change.
#[test]
#[ignore = "takes over the real mouse and keyboard; set ORIN_REAL_INPUT=1"]
fn desktop_real_modifier_keys() -> Result<()> {
    crate::rendered::real_flow::modifier_keys_edit_the_text()
}

/// Windows picks the window the wheel goes to by the real cursor.
#[test]
#[ignore = "takes over the real mouse and keyboard; set ORIN_REAL_INPUT=1"]
fn desktop_real_wheel_over_the_tree() -> Result<()> {
    crate::rendered::real_flow::the_wheel_scrolls_what_is_under_the_cursor()
}

/// A posted move is followed by a real one that says the cursor is elsewhere.
#[test]
#[ignore = "takes over the real mouse and keyboard; set ORIN_REAL_INPUT=1"]
fn desktop_real_hover_tooltip() -> Result<()> {
    crate::rendered::real_flow::hovering_a_button_shows_its_tooltip()
}

/// The driver hands keys to the keymap; here they come through Windows, as typed.
#[test]
#[ignore = "takes over the real mouse and keyboard; set ORIN_REAL_INPUT=1"]
fn desktop_real_tab_order() -> Result<()> {
    crate::rendered::real_flow::tab_goes_through_the_welcome_page()
}

/// A posted press activates no window, so what activating does to it isn't seen.
#[test]
#[ignore = "takes over the real mouse and keyboard; set ORIN_REAL_INPUT=1"]
fn desktop_real_first_click() -> Result<()> {
    crate::rendered::real_flow::the_first_click_on_an_unfocused_window_counts()
}

/// While the button is held Windows sends the moves to whoever captured the pointer.
#[test]
#[ignore = "takes over the real mouse and keyboard; set ORIN_REAL_INPUT=1"]
fn desktop_real_divider() -> Result<()> {
    crate::rendered::real_flow::a_divider_follows_the_real_button()
}
