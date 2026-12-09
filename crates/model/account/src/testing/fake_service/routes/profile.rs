// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 01:52:42.744340
//+ Revised: 	2026/11/30 03:59:38.821359
// -----------------------------------------------------------------------------

//! The stand-in's profile routes: the display name and the picture, with the service's checks of
//! both and its `ETag` and 304.

use super::{error, records::account};
use crate::{
    picture::{MAX_PNG, SIDE},
    profile::MAX_DISPLAY_NAME,
    testing::{
        fake_service::State,
        server::{Reply, Request},
    },
};
use serde_json::Value;

/// The reply to a profile route, or to a preferences route after it.
pub(super) fn answer(
    state: &mut State,
    request: &Request,
    (route, username): (&str, &str),
) -> Reply {
    match route {
        "PATCH /v1/account" => rename(state, &request.json(), username),
        "PUT /v1/account/picture" => upload(state, request, username),
        "GET /v1/account/picture" => picture(state, request, username),
        "DELETE /v1/account/picture" => {
            state.accounts.get_mut(username).expect("signed in").picture = None;
            Reply::empty(204)
        }
        _ => super::preferences::answer(state, request, (route, username)),
    }
}

fn rename(state: &mut State, body: &Value, username: &str) -> Reply {
    let name = match &body["display_name"] {
        Value::Null => None,
        Value::String(name) => {
            let trimmed = name.trim();
            let length = trimmed.chars().count();
            if length == 0 || length > MAX_DISPLAY_NAME || trimmed.chars().any(char::is_control) {
                return error(422, "bad_display_name");
            }
            Some(trimmed.to_owned())
        }
        _ => return error(400, "bad_request"),
    };
    state
        .accounts
        .get_mut(username)
        .expect("signed in")
        .display_name = name;
    Reply::json(200, &account(state, username))
}

fn upload(state: &mut State, request: &Request, username: &str) -> Reply {
    if request.header("content-type") != Some("image/png") || !request.body.starts_with(b"\x89PNG")
    {
        return error(415, "not_png");
    }
    if request.body.len() > MAX_PNG {
        return error(413, "too_large");
    }
    if size_of(&request.body) != Some((SIDE, SIDE)) {
        return error(422, "wrong_size");
    }
    let stored = state.accounts.get_mut(username).expect("signed in");
    stored.revisions += 1;
    stored.picture = Some((stored.revisions, request.body.clone()));
    Reply::json(200, &account(state, username))
}

fn picture(state: &State, request: &Request, username: &str) -> Reply {
    let Some((revision, png)) = &state.accounts[username].picture else {
        return error(404, "no_picture");
    };
    let tag = format!("\"{revision}\"");
    if request.header("if-none-match") == Some(tag.as_str()) {
        return Reply {
            headers: vec![("ETag".into(), tag)],
            ..Reply::empty(304)
        };
    }
    Reply {
        status: 200,
        headers: vec![
            ("Content-Type".into(), "image/png".into()),
            ("ETag".into(), tag),
        ],
        body: png.clone(),
        delivery: crate::testing::server::Delivery::Whole,
    }
}

/// The width and height a PNG's header declares.
fn size_of(png: &[u8]) -> Option<(u32, u32)> {
    let header = png.get(16..24)?;
    let width = u32::from_be_bytes(header[..4].try_into().ok()?);
    let height = u32::from_be_bytes(header[4..].try_into().ok()?);
    Some((width, height))
}
