// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:58.863945
//+ Revised: 	2026/11/29 23:27:58.863945
// -----------------------------------------------------------------------------

//! A tiny HTTP/1.1 server on `127.0.0.1`: each request is read whole and handed to a handler,
//! whose reply is sent as it says, including the broken ones (no answer at all, a body cut off).

mod wire;

use wire::{read_request, send};

use std::{
    io::BufReader,
    net::{TcpListener, TcpStream},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread,
    time::Duration,
};

/// A request as it arrived; header names lower-cased.
#[derive(Clone, Debug, Default)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Request {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(header, _)| header == name)
            .map(|(_, value)| value.as_str())
    }

    /// The body as JSON, or `Null` when it is none.
    pub fn json(&self) -> serde_json::Value {
        serde_json::from_slice(&self.body).unwrap_or(serde_json::Value::Null)
    }
}

/// How a reply is sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    Whole,
    /// Read the request and never answer.
    Hang,
    /// Declare the body's length, then send half of it and close.
    CutOff,
}

#[derive(Clone, Debug)]
pub struct Reply {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    pub delivery: Delivery,
}

impl Reply {
    pub fn json(status: u16, body: &serde_json::Value) -> Self {
        Self {
            status,
            headers: vec![("Content-Type".into(), "application/json".into())],
            body: body.to_string().into_bytes(),
            delivery: Delivery::Whole,
        }
    }

    pub fn empty(status: u16) -> Self {
        Self {
            status,
            headers: Vec::new(),
            body: Vec::new(),
            delivery: Delivery::Whole,
        }
    }
}

pub type Handler = Arc<dyn Fn(&Request) -> Reply + Send + Sync>;

/// The server; it stops accepting when dropped.
pub struct Server {
    address: String,
    requests: Arc<AtomicUsize>,
    stop: Arc<AtomicBool>,
}

impl Server {
    pub fn start(handler: Handler) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind the stand-in server");
        listener
            .set_nonblocking(true)
            .expect("non-blocking listener");
        let address = format!("http://{}", listener.local_addr().unwrap());
        let requests = Arc::new(AtomicUsize::new(0));
        let stop = Arc::new(AtomicBool::new(false));
        let (counted, stopping) = (requests.clone(), stop.clone());
        thread::Builder::new()
            .name("account-stand-in".into())
            .spawn(move || accept(&listener, &handler, &counted, &stopping))
            .expect("start the stand-in server");
        Self {
            address,
            requests,
            stop,
        }
    }

    /// Its address, `http://127.0.0.1:<port>`.
    pub fn url(&self) -> &str {
        &self.address
    }

    /// How many requests reached it.
    pub fn requests(&self) -> usize {
        self.requests.load(Ordering::Acquire)
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
    }
}

fn accept(
    listener: &TcpListener,
    handler: &Handler,
    requests: &Arc<AtomicUsize>,
    stop: &Arc<AtomicBool>,
) {
    while !stop.load(Ordering::Acquire) {
        match listener.accept() {
            Ok((stream, _)) => {
                let (handler, requests, stop) = (handler.clone(), requests.clone(), stop.clone());
                thread::spawn(move || answer(stream, &handler, &requests, &stop));
            }
            Err(_) => thread::sleep(Duration::from_millis(5)),
        }
    }
}

/// Answer the requests of one connection, until it closes or a reply ends it.
fn answer(stream: TcpStream, handler: &Handler, requests: &AtomicUsize, stop: &AtomicBool) {
    // Accepted from a non-blocking listener, which Windows passes on to the stream.
    if stream.set_nonblocking(false).is_err() {
        return;
    }
    let mut reader = BufReader::new(match stream.try_clone() {
        Ok(stream) => stream,
        Err(_) => return,
    });
    let mut writer = stream;
    while let Some(request) = read_request(&mut reader) {
        requests.fetch_add(1, Ordering::AcqRel);
        let reply = handler(&request);
        if !send(&mut writer, &reply, stop) {
            return;
        }
    }
}
