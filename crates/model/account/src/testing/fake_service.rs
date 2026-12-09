// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:58.606768
//+ Revised: 	2026/11/30 03:59:39.037955
// -----------------------------------------------------------------------------

//! A stand-in of the account service: the routes the app uses, with accounts and sessions in
//! memory, the service's rules and error answers, and any route made to fail on request. The app's
//! tests point at it (`ORIN_ACCOUNT_SERVICE` in a debug build), so none of them reaches a real
//! service.

mod profiles;
mod routes;

use super::server::{Handler, Reply, Request, Server};
use crate::endpoint::Endpoint;
use orin_http::Https;
use std::{
    collections::{BTreeMap, HashMap},
    sync::{Arc, Mutex, PoisonError},
};

/// How a route fails, until healed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fault {
    /// An error answer with this status and code, and `Retry-After` when given.
    Answer {
        status: u16,
        code: &'static str,
        retry_after: Option<u64>,
    },
    /// The request is read and never answered.
    Hang,
    /// The answer's body stops halfway.
    CutOff,
    /// An answer far larger than the service ever sends.
    Oversized,
    /// A 200 whose body isn't JSON.
    Garbled,
}

struct StoredAccount {
    password: String,
    code: String,
    created_at: String,
    display_name: Option<String>,
    /// The picture's revision and PNG.
    picture: Option<(u64, Vec<u8>)>,
    /// The last picture revision given, so a later upload gets a higher one.
    revisions: u64,
    /// The synced preferences: their revision, and the document once one was saved.
    preferences: (u64, Option<serde_json::Value>),
}

struct StoredSession {
    token: String,
    username: String,
    device_name: String,
}

#[derive(Default)]
struct State {
    accounts: BTreeMap<String, StoredAccount>,
    sessions: Vec<StoredSession>,
    faults: HashMap<String, Fault>,
    issued: u64,
    /// Every request's route, oldest first.
    log: Vec<String>,
}

/// The stand-in; it stops when dropped.
pub struct FakeService {
    server: Server,
    state: Arc<Mutex<State>>,
}

impl FakeService {
    pub fn start() -> Self {
        let state = Arc::new(Mutex::new(State::default()));
        let shared = state.clone();
        let handler: Handler = Arc::new(move |request: &Request| -> Reply {
            let mut state = shared.lock().unwrap_or_else(PoisonError::into_inner);
            routes::answer(&mut state, request)
        });
        Self {
            server: Server::start(handler),
            state,
        }
    }

    pub fn url(&self) -> &str {
        self.server.url()
    }

    /// The stand-in as a debug build asks it, over plain HTTP.
    pub fn endpoint(&self) -> Endpoint {
        Endpoint::at(self.url(), Https::Optional)
    }

    /// How many requests reached it.
    pub fn requests(&self) -> usize {
        self.server.requests()
    }

    /// An account made before the test, as on another computer; its recovery code comes back.
    pub fn add_account(&self, username: &str, password: &str) -> String {
        let mut state = self.state();
        routes::create(&mut state, username, password)
    }

    /// Another device signed in to `username`; its token comes back.
    pub fn add_session(&self, username: &str, device_name: &str) -> String {
        routes::open_session(&mut self.state(), username, device_name)
    }

    /// The recovery code `username` has now.
    pub fn recovery_code(&self, username: &str) -> Option<String> {
        self.state()
            .accounts
            .get(username)
            .map(|account| account.code.clone())
    }

    pub fn has_account(&self, username: &str) -> bool {
        self.state().accounts.contains_key(username)
    }

    /// How many devices are signed in to `username`.
    pub fn sessions_of(&self, username: &str) -> usize {
        let state = self.state();
        state
            .sessions
            .iter()
            .filter(|session| session.username == username)
            .count()
    }

    /// The requests that reached it, as `METHOD /path`, oldest first.
    pub fn routes(&self) -> Vec<String> {
        self.state().log.clone()
    }

    /// End every session, as another device signing everyone out would.
    pub fn end_sessions(&self) {
        self.state().sessions.clear();
    }

    /// Make `route` (`"POST /v1/sessions"`) fail as `fault` says until healed.
    pub fn fail(&self, route: &str, fault: Fault) {
        self.state().faults.insert(route.to_owned(), fault);
    }

    pub fn heal(&self, route: &str) {
        self.state().faults.remove(route);
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
