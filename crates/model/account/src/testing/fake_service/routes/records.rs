// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:58.766434
//+ Revised: 	2026/11/30 03:59:38.897070
// -----------------------------------------------------------------------------

//! The stand-in's records: accounts, their sessions and the codes and tokens it issues.

use crate::testing::fake_service::{State, StoredAccount, StoredSession};
use serde_json::{Value, json};

/// Every time the stand-in writes.
pub(super) const TIMESTAMP: &str = "2026-11-29T10:00:00Z";

/// A new account; its recovery code comes back.
pub(in crate::testing::fake_service) fn create(
    state: &mut State,
    username: &str,
    password: &str,
) -> String {
    let code = issue_code(state);
    let account = StoredAccount {
        password: password.to_owned(),
        code: code.clone(),
        created_at: TIMESTAMP.into(),
        display_name: None,
        picture: None,
        revisions: 0,
        preferences: (0, None),
    };
    state.accounts.insert(username.to_owned(), account);
    code
}

/// A new session of `username`; its token comes back.
pub(in crate::testing::fake_service) fn open_session(
    state: &mut State,
    username: &str,
    device_name: &str,
) -> String {
    state.issued += 1;
    let token = format!("stand-in-token-{}", state.issued);
    state.sessions.push(StoredSession {
        token: token.clone(),
        username: username.to_owned(),
        device_name: device_name.to_owned(),
    });
    token
}

/// A recovery code of the service's shape, 8 groups of 4, different each time.
pub(super) fn issue_code(state: &mut State) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    state.issued += 1;
    let mut seed = state.issued.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let characters: Vec<char> = (0..32)
        .map(|_| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            char::from(ALPHABET[(seed >> 59) as usize])
        })
        .collect();
    let groups: Vec<String> = characters
        .chunks(4)
        .map(|group| group.iter().collect())
        .collect();
    groups.join("-")
}

pub(super) fn owner(state: &State, token: &str) -> Option<String> {
    let session = state
        .sessions
        .iter()
        .find(|session| session.token == token)?;
    Some(session.username.clone())
}

pub(super) fn end_others(state: &mut State, username: &str, token: &str) {
    state
        .sessions
        .retain(|session| session.username != username || session.token == token);
}

pub(super) fn account(state: &State, username: &str) -> Value {
    let stored = &state.accounts[username];
    let revision = stored.picture.as_ref().map(|(revision, _)| *revision);
    json!({
        "username": username,
        "display_name": stored.display_name,
        "created_at": stored.created_at,
        "picture_revision": revision,
    })
}
