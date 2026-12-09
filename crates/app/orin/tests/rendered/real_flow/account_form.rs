// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:57.365997
//+ Revised: 	2026/11/29 23:27:57.365997
// -----------------------------------------------------------------------------

//! The Orin account's form with the real keyboard: Tab goes from the username to the password,
//! and a password typed through Windows lands in the masked field as bullets, never in the
//! driver's state.

use super::{RealInput, center};
use crate::rendered::{fixture::LaunchOptions, state::WIDE};
use anyhow::{Result, ensure};
use windows::Win32::UI::Input::KeyboardAndMouse::{VIRTUAL_KEY, VK_TAB};

/// What is typed, as the keys that type it: lower-case letters and digits only, so no layout
/// changes them.
const TYPED: &str = "secretkey42";

pub fn the_account_form_takes_tab_and_a_typed_password() -> Result<()> {
    let Some(input) = RealInput::take()? else {
        return Ok(());
    };
    let mut app = input.start(LaunchOptions {
        open_project: true,
        ..LaunchOptions::default()
    })?;
    app.resize(WIDE.0, WIDE.1)?;
    app.workspace().wait_loaded()?;
    app.orin_account().open_signed_out()?;
    input.click(center(&mut app, "orin-account-username")?)?;
    for key in "orintester".chars() {
        input.keys(&[], virtual_key(key))?;
    }
    input.keys(&[], VK_TAB)?;
    for key in TYPED.chars() {
        input.keys(&[], virtual_key(key))?;
    }
    let state = app.wait_for("sign in enabled by the typed password", |state| {
        crate::rendered::state::control_enabled(state, "orin-account-sign-in") == Some(true)
    })?;
    ensure!(
        !state.to_string().contains(TYPED),
        "the driver's state holds the password"
    );
    app.shutdown()?;
    app.assert_log_file_keeps_private(&[TYPED])
}

/// The key that types `character`: `A`–`Z` and `0`–`9` are their own codes.
fn virtual_key(character: char) -> VIRTUAL_KEY {
    VIRTUAL_KEY(u16::from(character.to_ascii_uppercase() as u8))
}
