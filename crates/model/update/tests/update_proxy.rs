// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 13:52:48.514296
//+ Revised: 	2026/11/25 19:51:00.650717
// -----------------------------------------------------------------------------

//! Update requests go where the proxy variables say, SOCKS proxies included, and never past them.
//!
//! The variables are read from the process's environment, so each test asks from a child process of
//! its own: this test program again, as `child_asks_the_updater`.

use orin_update::{
    source::{Http, Https, Timeouts},
    testing::release_server::{FixtureServer, Reply},
};
use std::{
    env,
    io::{self, Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    process::{Command, Output},
    thread,
    time::{Duration, Instant},
};

const URL_VARIABLE: &str = "ORIN_TEST_PROXIED_URL";
/// Every variable the HTTP client reads, so one set on this computer never decides a test.
const PROXY_VARIABLES: [&str; 8] = [
    "ALL_PROXY",
    "all_proxy",
    "HTTPS_PROXY",
    "https_proxy",
    "HTTP_PROXY",
    "http_proxy",
    "NO_PROXY",
    "no_proxy",
];
const TIMEOUT: Duration = Duration::from_secs(10);
const SOCKS5: u8 = 5;
const NO_PASSWORD: u8 = 0;
const IPV4: u8 = 1;
const DOMAIN: u8 = 3;

/// The child's part: ask for the URL the parent names. Nothing to do in a normal test run.
#[test]
fn child_asks_the_updater() {
    let Ok(url) = env::var(URL_VARIABLE) else {
        return;
    };
    let timeouts = Timeouts {
        connect: TIMEOUT,
        total: TIMEOUT,
        idle: TIMEOUT,
    };
    let answer = Http::new(timeouts, Https::Optional).text(&url, "text/plain", 1024);
    assert_eq!(answer.as_deref(), Ok("through the proxy"));
}

/// Ask for `url` in a child process whose only proxy variable is `ALL_PROXY=proxy`.
fn ask(url: &str, proxy: &str) -> Output {
    let mut command = Command::new(env::current_exe().unwrap());
    command.args(["--exact", "child_asks_the_updater", "--nocapture"]);
    for variable in PROXY_VARIABLES {
        command.env_remove(variable);
    }
    command.env("ALL_PROXY", proxy).env(URL_VARIABLE, url);
    command.output().unwrap()
}

/// A SOCKS5 proxy for one connection. It answers the request itself and returns where it was asked
/// to connect to, or an error when nobody connects.
fn socks_proxy() -> (String, thread::JoinHandle<io::Result<String>>) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let address = listener.local_addr().unwrap().to_string();
    listener.set_nonblocking(true).unwrap();
    let served = thread::spawn(move || serve(accept(&listener)?));
    (address, served)
}

/// The next connection, or an error when none comes in time.
fn accept(listener: &TcpListener) -> io::Result<TcpStream> {
    let deadline = Instant::now() + TIMEOUT;
    loop {
        match listener.accept() {
            Ok((stream, _)) => {
                stream.set_nonblocking(false)?;
                stream.set_read_timeout(Some(TIMEOUT))?;
                return Ok(stream);
            }
            Err(error) if error.kind() != io::ErrorKind::WouldBlock => return Err(error),
            Err(_) if Instant::now() >= deadline => return Err(io::ErrorKind::TimedOut.into()),
            Err(_) => thread::sleep(Duration::from_millis(5)),
        }
    }
}

fn serve(mut stream: TcpStream) -> io::Result<String> {
    let [version, methods] = read(&mut stream)?;
    assert_eq!(version, SOCKS5);
    stream.read_exact(&mut vec![0; methods.into()])?;
    stream.write_all(&[SOCKS5, NO_PASSWORD])?;
    let [_version, _connect, _reserved, kind] = read(&mut stream)?;
    let host = read_host(&mut stream, kind)?;
    let port = u16::from_be_bytes(read(&mut stream)?);
    stream.write_all(&[SOCKS5, 0, 0, IPV4, 0, 0, 0, 0, 0, 0])?;
    read_request(&mut stream)?;
    let body = "through the proxy";
    let length = body.len();
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{body}"
    )?;
    Ok(format!("{host}:{port}"))
}

fn read<const N: usize>(stream: &mut TcpStream) -> io::Result<[u8; N]> {
    let mut bytes = [0; N];
    stream.read_exact(&mut bytes)?;
    Ok(bytes)
}

fn read_host(stream: &mut TcpStream, kind: u8) -> io::Result<String> {
    if kind == IPV4 {
        return Ok(Ipv4Addr::from(read::<4>(stream)?).to_string());
    }
    assert_eq!(kind, DOMAIN);
    let [length] = read(stream)?;
    let mut name = vec![0; length.into()];
    stream.read_exact(&mut name)?;
    Ok(String::from_utf8_lossy(&name).into_owned())
}

/// Reads to the empty line that ends the request's headers.
fn read_request(stream: &mut TcpStream) -> io::Result<()> {
    let mut request = Vec::new();
    while !request.ends_with(b"\r\n\r\n") {
        request.extend(read::<1>(stream)?);
    }
    Ok(())
}

fn assert_asked(output: &Output) {
    let printed = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && printed.contains("1 passed"),
        "{printed}{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn regression_an_update_request_goes_through_a_socks_proxy_not_past_it() {
    // SOCKS support wasn't built in, so `ALL_PROXY=socks5://` was read and then passed by: every
    // check and download connected directly.
    let server = FixtureServer::start(vec![("/latest", Reply::ok("asked directly"))]);
    let (proxy, served) = socks_proxy();
    let output = ask(&server.url("/latest"), &format!("socks5://{proxy}"));
    let asked_for = served.join().unwrap().expect("the proxy was reached");
    assert_asked(&output);
    assert_eq!(server.url(""), format!("http://{asked_for}"));
    assert_eq!(server.total_requests(), 0, "nothing was asked directly");
}

#[test]
fn regression_a_socks5h_proxy_looks_the_server_up_itself() {
    // Without SOCKS support a `socks5h://` proxy left every check without an address to ask.
    // `.invalid` never resolves, so only the proxy can have been given the name.
    let (proxy, served) = socks_proxy();
    let output = ask(
        "http://updates.invalid/latest",
        &format!("socks5h://{proxy}"),
    );
    let asked_for = served.join().unwrap().expect("the proxy was reached");
    assert_asked(&output);
    assert_eq!(asked_for, "updates.invalid:80");
}

#[test]
fn regression_an_unreadable_proxy_is_refused_not_passed_by() {
    // A proxy the client can't read was skipped, and the request went out directly.
    let server = FixtureServer::start(vec![("/latest", Reply::ok("asked directly"))]);
    let output = ask(&server.url("/latest"), "tor://127.0.0.1:9050");
    let printed = String::from_utf8_lossy(&output.stderr);
    assert!(
        printed.contains("ALL_PROXY doesn't name a proxy Orin can use"),
        "{printed}"
    );
    assert_eq!(server.total_requests(), 0, "nothing was asked directly");
}
