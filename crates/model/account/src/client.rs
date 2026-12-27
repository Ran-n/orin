/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 23:27:57.439625
+ Revised: 	2026/12/27 04:18:27.505087
*/

//! The account service's client: one blocking call per route the app uses, through `orin-http`, so
//! it shares the updater's timeouts, HTTPS rule, proxy check and failure sentences. The profile's
//! routes (display name and picture) are in `profile`, the synced preferences' in `preferences`.

mod answer;
mod preferences;
mod profile;

pub use preferences::Saved;
pub use profile::Fetched;

use super::{
    endpoint::Endpoint,
    error::AccountError,
    secret::Secret,
    wire::{Account, Credentials, PasswordChange, Recovery, Session, SignedIn, WithCode},
};
use answer::{Reply, expect_empty, expect_json};
use orin_http::{Budget, Timeouts, agent, failure, proxy};
use serde_json::{Value, json};
use std::time::Duration;
use ureq::RequestBuilder;

/// How long an account request may take: connecting, then the whole answer. A password check on a
/// small server takes a moment, so it waits longer than a release check would need.
const TIMEOUTS: Timeouts = Timeouts {
    connect: Duration::from_secs(10),
    total: Duration::from_secs(20),
    idle: Duration::from_secs(20),
};

/// The HTTP methods the routes use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Method {
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

/// What a request sends.
enum Body {
    Json(Value),
    /// A picture, sent as `image/png`.
    Png(Vec<u8>),
}

/// One request: its route, the token it carries, its headers and its body.
struct Call<'a> {
    method: Method,
    path: &'static str,
    token: Option<&'a Secret>,
    headers: Vec<(&'static str, String)>,
    body: Option<Body>,
    /// The largest answer read.
    limit: u64,
}

impl<'a> Call<'a> {
    fn new(method: Method, path: &'static str) -> Self {
        Self {
            method,
            path,
            token: None,
            headers: Vec::new(),
            body: None,
            limit: answer::MAX_ANSWER,
        }
    }

    fn token(mut self, token: &'a Secret) -> Self {
        self.token = Some(token);
        self
    }

    fn body(mut self, body: Value) -> Self {
        self.body = Some(Body::Json(body));
        self
    }

    fn png(mut self, png: Vec<u8>) -> Self {
        self.body = Some(Body::Png(png));
        self
    }

    fn header(mut self, name: &'static str, value: String) -> Self {
        self.headers.push((name, value));
        self
    }

    fn limit(mut self, limit: u64) -> Self {
        self.limit = limit;
        self
    }
}

/// The client of one service.
#[derive(Clone)]
pub struct AccountClient {
    base: String,
    agent: ureq::Agent,
}

impl AccountClient {
    pub fn new(endpoint: &Endpoint) -> Self {
        Self::with_timeouts(endpoint, TIMEOUTS)
    }

    /// A client for the tests that don't measure time: on a computer busy with builds, their own
    /// server has taken over 20 s to answer.
    #[cfg(any(test, feature = "test-support"))]
    pub fn patient(endpoint: &Endpoint) -> Self {
        let long = Duration::from_secs(180);
        let timeouts = Timeouts {
            connect: long,
            total: long,
            idle: long,
        };
        Self::with_timeouts(endpoint, timeouts)
    }

    /// A client that gives up sooner, for the tests of a hung server.
    pub fn with_timeouts(endpoint: &Endpoint, timeouts: Timeouts) -> Self {
        Self {
            base: endpoint.url.clone(),
            agent: agent(timeouts, endpoint.https, Budget::Whole),
        }
    }

    /// `POST /v1/accounts`: a new account, signed in on this device.
    pub fn register(&self, credentials: &Credentials) -> Result<WithCode, AccountError> {
        let call = Call::new(Method::Post, "/v1/accounts").body(credentials.body());
        expect_json(self.send(call)?, 201)
    }

    /// `POST /v1/sessions`: sign in on this device.
    pub fn sign_in(&self, credentials: &Credentials) -> Result<SignedIn, AccountError> {
        let call = Call::new(Method::Post, "/v1/sessions").body(credentials.body());
        expect_json(self.send(call)?, 201)
    }

    /// `POST /v1/accounts/recover`: a new password with the recovery code, which is replaced.
    pub fn recover(&self, recovery: &Recovery) -> Result<WithCode, AccountError> {
        let call = Call::new(Method::Post, "/v1/accounts/recover").body(recovery.body());
        expect_json(self.send(call)?, 200)
    }

    /// `DELETE /v1/sessions/current`: this token stops working.
    pub fn sign_out(&self, token: &Secret) -> Result<(), AccountError> {
        let call = Call::new(Method::Delete, "/v1/sessions/current").token(token);
        expect_empty(self.send(call)?, 204)
    }

    /// `GET /v1/sessions`: the signed-in devices, oldest first.
    pub fn sessions(&self, token: &Secret) -> Result<Vec<Session>, AccountError> {
        let call = Call::new(Method::Get, "/v1/sessions").token(token);
        let sessions: super::wire::Sessions = expect_json(self.send(call)?, 200)?;
        Ok(sessions.sessions)
    }

    /// `DELETE /v1/sessions`: every other device is signed out.
    pub fn sign_out_others(&self, token: &Secret) -> Result<(), AccountError> {
        let call = Call::new(Method::Delete, "/v1/sessions").token(token);
        expect_empty(self.send(call)?, 204)
    }

    /// `GET /v1/account`: who the token belongs to, which also checks it is still good.
    pub fn account(&self, token: &Secret) -> Result<Account, AccountError> {
        let call = Call::new(Method::Get, "/v1/account").token(token);
        expect_json(self.send(call)?, 200)
    }

    /// `PUT /v1/account/password`: every other device is signed out.
    pub fn change_password(
        &self,
        token: &Secret,
        change: &PasswordChange,
    ) -> Result<(), AccountError> {
        let call = Call::new(Method::Put, "/v1/account/password")
            .token(token)
            .body(change.body());
        expect_empty(self.send(call)?, 204)
    }

    /// `DELETE /v1/account`: the account and everything of it.
    pub fn delete_account(&self, token: &Secret, password: &Secret) -> Result<(), AccountError> {
        let call = Call::new(Method::Delete, "/v1/account")
            .token(token)
            .body(json!({"password": password.expose()}));
        expect_empty(self.send(call)?, 204)
    }

    /// Send `call` and take its answer, refusing first when the proxy variables can't be used.
    fn send(&self, call: Call<'_>) -> Result<Reply, AccountError> {
        proxy::check().map_err(|refused| AccountError::Unreachable(refused.to_string()))?;
        let url = format!("{}{}", self.base, call.path);
        let extra = Extra {
            token: call.token,
            headers: &call.headers,
        };
        let sent = match (call.method, call.body) {
            (Method::Get, _) => extra.apply(self.agent.get(&url)).call(),
            (Method::Delete, None) => extra.apply(self.agent.delete(&url)).call(),
            (Method::Delete, body) => {
                with_body(extra.apply(self.agent.delete(&url)).force_send_body(), body)
            }
            (Method::Post, body) => with_body(extra.apply(self.agent.post(&url)), body),
            (Method::Put, body) => with_body(extra.apply(self.agent.put(&url)), body),
            (Method::Patch, body) => with_body(extra.apply(self.agent.patch(&url)), body),
        };
        let response = sent.map_err(|error| AccountError::Unreachable(failure(error)))?;
        Reply::read(response, call.limit)
    }
}

/// What every request adds to its route: the bearer token and the headers.
struct Extra<'a> {
    token: Option<&'a Secret>,
    headers: &'a [(&'static str, String)],
}

impl Extra<'_> {
    fn apply<B>(&self, request: RequestBuilder<B>) -> RequestBuilder<B> {
        let request = authorized(request, self.token);
        self.headers.iter().fold(request, |request, (name, value)| {
            request.header(*name, value)
        })
    }
}

/// The request with the bearer token, when it carries one.
fn authorized<B>(request: RequestBuilder<B>, token: Option<&Secret>) -> RequestBuilder<B> {
    match token {
        Some(token) => request.header("Authorization", format!("Bearer {}", token.expose())),
        None => request,
    }
}

/// Send `body`: JSON (an empty object when there is none) or a PNG.
fn with_body(
    request: RequestBuilder<ureq::typestate::WithBody>,
    body: Option<Body>,
) -> Result<ureq::http::Response<ureq::Body>, ureq::Error> {
    match body {
        Some(Body::Png(png)) => request.content_type("image/png").send(png),
        Some(Body::Json(body)) => request
            .content_type("application/json")
            .send(body.to_string()),
        None => request.content_type("application/json").send("{}"),
    }
}
