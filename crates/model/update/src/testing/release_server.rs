// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/12 22:43:38.812134
//+ Revised: 	2026/11/24 07:48:24.138733
// -----------------------------------------------------------------------------

//! A tiny HTTP/1.1 server on `127.0.0.1` for update tests: fixed replies per path, request
//! counts, error statuses, and connections that never answer.

mod serve;

use serve::serve;
use std::{
    collections::HashMap,
    net::{TcpListener, TcpStream},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

#[derive(Clone, Debug)]
pub struct Reply {
    status: u16,
    body: Vec<u8>,
    /// A `Content-Length` other than the body's real size.
    declared: Option<u64>,
    /// Accept the request and never answer.
    hang: bool,
    /// Pause between 64 KiB chunks of the body.
    pace: Option<Duration>,
    /// Send this much of the body, then nothing, with the connection held open.
    stall: Option<usize>,
}

impl Reply {
    pub fn ok(body: impl Into<Vec<u8>>) -> Self {
        Self {
            status: 200,
            body: body.into(),
            declared: None,
            hang: false,
            pace: None,
            stall: None,
        }
    }

    pub fn status(status: u16) -> Self {
        Self {
            status,
            body: br#"{"message":"refused"}"#.to_vec(),
            declared: None,
            hang: false,
            pace: None,
            stall: None,
        }
    }

    pub fn hang() -> Self {
        Self {
            hang: true,
            ..Self::status(200)
        }
    }

    /// Send the body slowly, so a test can act in the middle of a download.
    pub fn paced(mut self, pause: Duration) -> Self {
        self.pace = Some(pause);
        self
    }

    /// Stop sending after `sent` bytes of the body, as a server that dies mid-download does.
    pub fn stalling_after(mut self, sent: usize) -> Self {
        self.stall = Some(sent);
        self
    }

    pub fn declaring_length(mut self, length: u64) -> Self {
        self.declared = Some(length);
        self
    }
}

pub struct FixtureServer {
    address: String,
    routes: Arc<Mutex<HashMap<String, Reply>>>,
    counts: Arc<Mutex<HashMap<String, Requests>>>,
    stop: Arc<AtomicBool>,
}

/// How many requests reached a path, and the last one's headers.
type Requests = (usize, Vec<(String, String)>);

impl FixtureServer {
    pub fn start(routes: Vec<(&str, Reply)>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind the fixture server");
        listener
            .set_nonblocking(true)
            .expect("non-blocking listener");
        let address = format!("http://{}", listener.local_addr().unwrap());
        let routes = Arc::new(Mutex::new(route_table(routes)));
        let counts = Arc::new(Mutex::new(HashMap::new()));
        let stop = Arc::new(AtomicBool::new(false));
        spawn_accept_loop(listener, routes.clone(), counts.clone(), stop.clone());
        Self {
            address,
            routes,
            counts,
            stop,
        }
    }

    pub fn url(&self, path: &str) -> String {
        format!("{}{path}", self.address)
    }

    /// Replace or add the reply for `path`.
    pub fn route(&self, path: &str, reply: Reply) {
        self.routes.lock().unwrap().insert(path.to_owned(), reply);
    }

    /// How many requests reached `path`.
    pub fn requests(&self, path: &str) -> usize {
        self.counts
            .lock()
            .unwrap()
            .get(path)
            .map_or(0, |requests| requests.0)
    }

    /// The headers of the last request to `path`, names lower-cased.
    pub fn headers(&self, path: &str) -> Vec<(String, String)> {
        self.counts
            .lock()
            .unwrap()
            .get(path)
            .map(|requests| requests.1.clone())
            .unwrap_or_default()
    }

    /// Requests to every path.
    pub fn total_requests(&self) -> usize {
        self.counts
            .lock()
            .unwrap()
            .values()
            .map(|requests| requests.0)
            .sum()
    }
}

fn route_table(routes: Vec<(&str, Reply)>) -> HashMap<String, Reply> {
    routes
        .into_iter()
        .map(|(path, reply)| (path.to_owned(), reply))
        .collect()
}

/// Accepts connections until the server stops, answering each on a thread of its own.
fn spawn_accept_loop(
    listener: TcpListener,
    routes: Arc<Mutex<HashMap<String, Reply>>>,
    counts: Arc<Mutex<HashMap<String, Requests>>>,
    stop: Arc<AtomicBool>,
) {
    thread::Builder::new()
        .name("update-fixture".into())
        .spawn(move || {
            while !stop.load(Ordering::Acquire) {
                match listener.accept() {
                    Ok((stream, _)) => answer_in_thread(stream, &routes, &counts, &stop),
                    Err(_) => thread::sleep(Duration::from_millis(5)),
                }
            }
        })
        .expect("start the fixture server");
}

fn answer_in_thread(
    stream: TcpStream,
    routes: &Arc<Mutex<HashMap<String, Reply>>>,
    counts: &Arc<Mutex<HashMap<String, Requests>>>,
    stop: &Arc<AtomicBool>,
) {
    let (routes, counts, stop) = (routes.clone(), counts.clone(), stop.clone());
    thread::spawn(move || serve(stream, &routes, &counts, &stop));
}

impl Drop for FixtureServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
    }
}
