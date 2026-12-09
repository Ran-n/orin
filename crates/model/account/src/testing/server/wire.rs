// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:58.960860
//+ Revised: 	2026/11/29 23:27:58.960860
// -----------------------------------------------------------------------------

//! Reading a request off the connection and writing a reply onto it.

use super::{Delivery, Reply, Request};
use std::{
    io::{BufRead, Write},
    net::TcpStream,
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::Duration,
};

pub(super) fn read_request(reader: &mut impl BufRead) -> Option<Request> {
    let mut line = String::new();
    reader.read_line(&mut line).ok().filter(|read| *read > 0)?;
    let mut parts = line.split_whitespace();
    let (method, path) = (parts.next()?.to_owned(), parts.next()?.to_owned());
    let headers = read_headers(reader)?;
    let length = headers
        .iter()
        .find(|(name, _)| name == "content-length")
        .and_then(|(_, value)| value.parse().ok())
        .unwrap_or(0);
    let mut body = vec![0; length];
    reader.read_exact(&mut body).ok()?;
    Some(Request {
        method,
        path,
        headers,
        body,
    })
}

fn read_headers(reader: &mut impl BufRead) -> Option<Vec<(String, String)>> {
    let mut headers = Vec::new();
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).ok()?;
        let line = line.trim_end();
        if line.is_empty() {
            return Some(headers);
        }
        let (name, value) = line.split_once(':')?;
        headers.push((name.trim().to_lowercase(), value.trim().to_owned()));
    }
}

/// Send `reply`; whether the connection can take another request.
pub(super) fn send(writer: &mut TcpStream, reply: &Reply, stop: &AtomicBool) -> bool {
    match reply.delivery {
        Delivery::Hang => {
            while !stop.load(Ordering::Acquire) {
                thread::sleep(Duration::from_millis(20));
            }
            false
        }
        Delivery::CutOff => {
            let half = &reply.body[..reply.body.len() / 2];
            let _ = writer
                .write_all(&head(reply, reply.body.len()))
                .and_then(|()| writer.write_all(half));
            false
        }
        Delivery::Whole => {
            let sent = writer.write_all(&head(reply, reply.body.len()));
            sent.and_then(|()| writer.write_all(&reply.body)).is_ok()
        }
    }
}

fn head(reply: &Reply, length: usize) -> Vec<u8> {
    let mut head = format!(
        "HTTP/1.1 {} Stand-in\r\nContent-Length: {length}\r\n",
        reply.status
    );
    for (name, value) in &reply.headers {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    head.push_str("\r\n");
    head.into_bytes()
}
