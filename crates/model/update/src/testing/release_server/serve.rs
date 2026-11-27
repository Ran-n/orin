// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 13:03:46.015385
//+ Revised: 	2026/11/24 07:48:24.263483
// -----------------------------------------------------------------------------

//! Answering one request on the fixture server: reading its path and headers, recording them, and
//! sending the reply, with the pauses and hangs a test asks for.

use super::{Reply, Requests};
use std::{
    collections::HashMap,
    io::{BufRead, BufReader, Write},
    net::TcpStream,
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

pub(super) fn serve(
    stream: TcpStream,
    routes: &Mutex<HashMap<String, Reply>>,
    counts: &Mutex<HashMap<String, Requests>>,
    stop: &AtomicBool,
) {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let Some(path) = read_request(&stream, counts) else {
        return;
    };
    let reply = reply_for(routes, &path);
    if reply.hang {
        wait_until_stopped(stop);
        return;
    }
    respond(stream, &reply, stop);
}

/// The reply routed to `path`, or a refusal when no route names it.
fn reply_for(routes: &Mutex<HashMap<String, Reply>>, path: &str) -> Reply {
    routes
        .lock()
        .unwrap()
        .get(path)
        .cloned()
        .unwrap_or_else(|| Reply::status(404))
}

/// Reads the request line and headers, records them against the path, and returns the path.
fn read_request(stream: &TcpStream, counts: &Mutex<HashMap<String, Requests>>) -> Option<String> {
    let mut reader = BufReader::new(stream.try_clone().ok()?);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).is_err() {
        return None;
    }
    let path = request_line
        .split_whitespace()
        .nth(1)
        .unwrap_or("/")
        .to_owned();
    let headers = read_headers(&mut reader)?;
    let mut log = counts.lock().unwrap();
    let entry = log.entry(path.clone()).or_default();
    entry.0 += 1;
    entry.1 = headers;
    Some(path)
}

/// The headers up to the blank line, names lower-cased; `None` when the client hangs up first.
fn read_headers(reader: &mut BufReader<TcpStream>) -> Option<Vec<(String, String)>> {
    let mut headers = Vec::new();
    loop {
        let mut header = String::new();
        match reader.read_line(&mut header) {
            Ok(0) | Err(_) => return None,
            Ok(_) if header == "\r\n" || header == "\n" => return Some(headers),
            Ok(_) => {
                if let Some((name, value)) = header.split_once(':') {
                    headers.push((name.trim().to_ascii_lowercase(), value.trim().to_owned()));
                }
            }
        }
    }
}

/// A connection that never answers is held open until the server stops.
fn wait_until_stopped(stop: &AtomicBool) {
    while !stop.load(Ordering::Acquire) {
        thread::sleep(Duration::from_millis(20));
    }
}

fn respond(mut stream: TcpStream, reply: &Reply, stop: &AtomicBool) {
    let length = reply.declared.unwrap_or(reply.body.len() as u64);
    let head = format!(
        "HTTP/1.1 {} Fixture\r\nContent-Length: {length}\r\nContent-Type: application/octet-stream\r\nConnection: close\r\n\r\n",
        reply.status
    );
    // A client may hang up early (a refused size, a cancel): that is the point of the test.
    let _ = stream.write_all(head.as_bytes());
    let sent = reply.stall.map_or(&*reply.body, |sent| &reply.body[..sent]);
    match reply.pace {
        None => {
            let _ = stream.write_all(sent);
        }
        Some(pause) => write_paced(&mut stream, sent, pause, stop),
    }
    let _ = stream.flush();
    if reply.stall.is_some() {
        wait_until_stopped(stop);
    }
}

/// Sends the body in 64 KiB pieces with `pause` between them, stopping when the client leaves.
fn write_paced(stream: &mut TcpStream, body: &[u8], pause: Duration, stop: &AtomicBool) {
    for chunk in body.chunks(64 * 1024) {
        if stop.load(Ordering::Acquire) || stream.write_all(chunk).is_err() {
            return;
        }
        thread::sleep(pause);
    }
}
