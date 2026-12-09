// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:58.678773
//+ Revised: 	2026/11/30 03:59:38.967845
// -----------------------------------------------------------------------------

//! The stand-in's routes, as `docs/api.md` of the service describes them.

mod preferences;
mod profile;
mod records;

use records::{account, end_others, issue_code, owner};
pub(super) use records::{create, open_session};

use super::{Fault, State};
use crate::{
    rules::{normalized_code, password_problem, username_problem},
    testing::server::{Delivery, Reply, Request},
};
use serde_json::{Value, json};

use records::TIMESTAMP;

/// The reply to `request`: its route's fault when it has one, else what the service answers.
pub(super) fn answer(state: &mut State, request: &Request) -> Reply {
    let route = format!("{} {}", request.method, request.path);
    state.log.push(route.clone());
    match state.faults.get(&route) {
        Some(fault) => faulty(fault),
        None => routed(state, request, &route),
    }
}

fn routed(state: &mut State, request: &Request, route: &str) -> Reply {
    match route {
        "GET /healthz" => Reply::empty(200),
        "POST /v1/accounts" => register(state, &request.json()),
        "POST /v1/sessions" => sign_in(state, &request.json()),
        "POST /v1/accounts/recover" => recover(state, &request.json()),
        _ => with_token(state, request, route),
    }
}

/// The routes that need a bearer token.
fn with_token(state: &mut State, request: &Request, route: &str) -> Reply {
    let Some(header) = request.header("authorization") else {
        return error(401, "missing_token");
    };
    let token = header.trim_start_matches("Bearer ").to_owned();
    let Some(username) = owner(state, &token) else {
        return error(401, "invalid_token");
    };
    match route {
        "GET /v1/account" => Reply::json(200, &account(state, &username)),
        "GET /v1/sessions" => sessions(state, &username, &token),
        "DELETE /v1/sessions/current" => {
            state.sessions.retain(|session| session.token != token);
            Reply::empty(204)
        }
        "DELETE /v1/sessions" => {
            end_others(state, &username, &token);
            Reply::empty(204)
        }
        "PUT /v1/account/password" => change_password(state, &request.json(), (&username, &token)),
        "DELETE /v1/account" => delete(state, &request.json(), &username),
        _ => profile::answer(state, request, (route, &username)),
    }
}

fn register(state: &mut State, body: &Value) -> Reply {
    let (username, password) = (
        text(body, "username").to_lowercase(),
        text(body, "password"),
    );
    if username_problem(&username).is_some() {
        return error(422, "bad_username");
    }
    if password_problem(&password, &username).is_some() {
        return error(422, "weak_password");
    }
    if state.accounts.contains_key(&username) {
        return error(409, "username_taken");
    }
    let code = create(state, &username, &password);
    let token = open_session(state, &username, &text(body, "device_name"));
    let made = json!({"token": token, "recovery_code": code, "account": account(state, &username)});
    Reply::json(201, &made)
}

fn sign_in(state: &mut State, body: &Value) -> Reply {
    let username = text(body, "username").to_lowercase();
    let matches = state
        .accounts
        .get(&username)
        .is_some_and(|account| account.password == text(body, "password"));
    if !matches {
        return error(401, "wrong_credentials");
    }
    let token = open_session(state, &username, &text(body, "device_name"));
    Reply::json(
        201,
        &json!({"token": token, "account": account(state, &username)}),
    )
}

fn recover(state: &mut State, body: &Value) -> Reply {
    let username = text(body, "username").to_lowercase();
    let code = normalized_code(&text(body, "recovery_code"));
    let new_password = text(body, "new_password");
    let Some(stored) = state.accounts.get(&username) else {
        return error(401, "wrong_credentials");
    };
    if normalized_code(&stored.code) != code {
        return error(401, "wrong_credentials");
    }
    if password_problem(&new_password, &username).is_some() {
        return error(422, "weak_password");
    }
    let new_code = issue_code(state);
    let stored = state.accounts.get_mut(&username).expect("checked above");
    (stored.password, stored.code) = (new_password, new_code.clone());
    state
        .sessions
        .retain(|session| session.username != username);
    let token = open_session(state, &username, &text(body, "device_name"));
    let made =
        json!({"token": token, "recovery_code": new_code, "account": account(state, &username)});
    Reply::json(200, &made)
}

fn change_password(state: &mut State, body: &Value, (username, token): (&str, &str)) -> Reply {
    let new_password = text(body, "new_password");
    let stored = &state.accounts[username];
    if stored.password != text(body, "current_password") {
        return error(401, "wrong_credentials");
    }
    if password_problem(&new_password, username).is_some() {
        return error(422, "weak_password");
    }
    state
        .accounts
        .get_mut(username)
        .expect("signed in")
        .password = new_password;
    end_others(state, username, token);
    Reply::empty(204)
}

fn delete(state: &mut State, body: &Value, username: &str) -> Reply {
    if state.accounts[username].password != text(body, "password") {
        return error(401, "wrong_credentials");
    }
    state.accounts.remove(username);
    state
        .sessions
        .retain(|session| session.username != username);
    Reply::empty(204)
}

fn sessions(state: &State, username: &str, token: &str) -> Reply {
    let sessions: Vec<Value> = state
        .sessions
        .iter()
        .filter(|session| session.username == username)
        .map(|session| {
            json!({
                "device_name": session.device_name,
                "created_at": TIMESTAMP,
                "last_used_at": TIMESTAMP,
                "current": session.token == token,
            })
        })
        .collect();
    Reply::json(200, &json!({"sessions": sessions}))
}

fn text(body: &Value, field: &str) -> String {
    body[field].as_str().unwrap_or_default().to_owned()
}

pub(super) fn error(status: u16, code: &str) -> Reply {
    Reply::json(
        status,
        &json!({"error": {"code": code, "message": "From the stand-in."}}),
    )
}

fn faulty(fault: &Fault) -> Reply {
    match fault {
        Fault::Answer {
            status,
            code,
            retry_after,
        } => {
            let mut reply = error(*status, code);
            if let Some(seconds) = retry_after {
                reply
                    .headers
                    .push(("Retry-After".into(), seconds.to_string()));
            }
            reply
        }
        Fault::Hang => Reply {
            delivery: Delivery::Hang,
            ..Reply::empty(200)
        },
        Fault::CutOff => Reply {
            delivery: Delivery::CutOff,
            ..Reply::json(200, &json!({"padding": "x".repeat(512)}))
        },
        Fault::Oversized => Reply::json(200, &json!({"padding": "x".repeat(128 * 1024)})),
        Fault::Garbled => Reply {
            body: b"<html>not the service</html>".to_vec(),
            ..Reply::empty(200)
        },
    }
}
