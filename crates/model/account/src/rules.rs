/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 23:27:58.281100
+ Revised: 	2026/12/27 03:49:33.779183
*/

//! The service's rules for what it accepts, checked as the user types, so the primary button is
//! enabled only for what the service would take, and what is missing is said under the field.

use crate::texts::fields as texts;

/// Usernames: 3 to 32 of `a-z 0-9 _ -`, starting with a letter, after lower-casing.
pub const USERNAME_LENGTH: (usize, usize) = (3, 32);
/// Passwords: 10 to 128 characters, not the username.
pub const PASSWORD_LENGTH: (usize, usize) = (10, 128);
/// A recovery code: 32 letters and digits, shown in 8 groups of 4.
pub const RECOVERY_CODE_LENGTH: usize = 32;
/// A device's name: 1 to 64 characters after trimming, without control characters.
pub const DEVICE_NAME_LENGTH: usize = 64;

/// What the username still lacks, or `None` when the service would take it.
pub fn username_problem(username: &str) -> Option<&'static str> {
    let name = username.to_lowercase();
    let length = name.chars().count();
    if length < USERNAME_LENGTH.0 {
        return Some(texts::username_short());
    }
    if length > USERNAME_LENGTH.1 {
        return Some(texts::username_long());
    }
    if !name.starts_with(|first: char| first.is_ascii_lowercase()) {
        return Some(texts::username_start());
    }
    let allowed = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-';
    (!name.chars().all(allowed)).then(texts::username_characters)
}

/// What the password still lacks, or `None` when the service would take it beside `username`.
pub fn password_problem(password: &str, username: &str) -> Option<&'static str> {
    let length = password.chars().count();
    if length < PASSWORD_LENGTH.0 {
        return Some(texts::password_short());
    }
    if length > PASSWORD_LENGTH.1 {
        return Some(texts::password_long());
    }
    (password.to_lowercase() == username.to_lowercase()).then(texts::password_is_username)
}

/// What a password being checked (to sign in, change it or delete the account) lacks: only that it
/// is there. Its length was the service's rule when it was set, and may have been another one.
pub fn entered_problem(password: &str) -> Option<&'static str> {
    password.is_empty().then(texts::password_missing)
}

/// The recovery code as the service reads it: any case, with or without dashes or spaces.
pub fn normalized_code(code: &str) -> String {
    code.chars()
        .filter(|c| !matches!(c, '-' | ' '))
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

/// What the recovery code still lacks, or `None` when it has the code's shape.
pub fn recovery_code_problem(code: &str) -> Option<&'static str> {
    let code = normalized_code(code);
    let shaped = code.chars().count() == RECOVERY_CODE_LENGTH
        && code.chars().all(|c| c.is_ascii_alphanumeric());
    (!shaped).then(texts::recovery_code)
}

/// `name` as the service takes a device's name: trimmed, without control characters, at most 64
/// characters, and never empty.
pub fn device_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .trim()
        .chars()
        .take(DEVICE_NAME_LENGTH)
        .collect();
    let cleaned = cleaned.trim().to_owned();
    if cleaned.is_empty() {
        "Orin".to_owned()
    } else {
        cleaned
    }
}

#[cfg(test)]
mod tests;
