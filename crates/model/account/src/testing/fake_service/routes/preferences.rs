// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/30 03:59:35.176839
//+ Revised: 	2026/11/30 03:59:35.176839
// -----------------------------------------------------------------------------

//! The stand-in's preferences routes, with the service's checks: a revision named in `If-Match`
//! (quoted or not), an object of at most 32 KiB, and the current document with a stale save's 412.

use super::error;
use crate::{
    preferences::MAX_DOCUMENT,
    testing::{
        fake_service::State,
        server::{Reply, Request},
    },
};
use serde_json::{Value, json};

/// The reply to a preferences route, or 404 for any other.
pub(super) fn answer(
    state: &mut State,
    request: &Request,
    (route, username): (&str, &str),
) -> Reply {
    let stored = &mut state
        .accounts
        .get_mut(username)
        .expect("signed in")
        .preferences;
    match route {
        "GET /v1/preferences" => Reply::json(200, &current(stored)),
        "PUT /v1/preferences" => save(stored, request),
        "DELETE /v1/preferences" => {
            *stored = (stored.0 + 1, None);
            Reply::empty(204)
        }
        _ => error(404, "not_found"),
    }
}

fn current((revision, document): &(u64, Option<Value>)) -> Value {
    json!({"revision": revision, "document": document})
}

fn save(stored: &mut (u64, Option<Value>), request: &Request) -> Reply {
    let Some(named) = request.header("if-match") else {
        return error(428, "revision_required");
    };
    if request.body.len() > MAX_DOCUMENT {
        return error(413, "too_large");
    }
    let Ok(document) = serde_json::from_slice::<Value>(&request.body) else {
        return error(415, "not_json");
    };
    if !document.is_object() {
        return error(422, "not_an_object");
    }
    if named.trim_matches('"').parse::<u64>().ok() != Some(stored.0) {
        let error = json!({"code": "preferences_changed", "message": "From the stand-in."});
        return Reply::json(412, &json!({"error": error, "current": current(stored)}));
    }
    *stored = (stored.0 + 1, Some(document));
    Reply::json(200, &json!({"revision": stored.0}))
}
