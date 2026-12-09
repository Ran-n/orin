// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:49.122133
//+ Revised: 	2026/11/29 23:28:02.173596
// -----------------------------------------------------------------------------

//! Tests of the forge sources and the HTTP client against a local server.

use super::*;
use crate::testing::release_server::{FixtureServer, Reply};
use std::{io::Read, time::Duration};

fn quick() -> Timeouts {
    Timeouts {
        connect: Duration::from_secs(1),
        total: Duration::from_secs(2),
        idle: Duration::from_secs(2),
    }
}

fn names(sources: &[Box<dyn ReleaseSource + Send + Sync>]) -> Vec<&'static str> {
    sources.iter().map(|source| source.name()).collect()
}

#[test]
fn unit_github_is_asked_before_gitlab() {
    let (sources, _) = sources_from(None, quick());
    assert_eq!(names(&sources), ["GitHub", "GitLab"]);
}

#[test]
fn unit_real_sources_refuse_plain_http() {
    let (_, http) = sources_from(None, quick());
    assert_eq!(
        http.text("http://127.0.0.1:9/latest", "application/json", 10),
        Err(UpdateError::Network("the server didn't use HTTPS".into()))
    );
}

#[test]
fn unit_override_points_both_sources_at_another_server() {
    let github = include_str!("../../tests/golden/update/github-latest.json");
    let gitlab = include_str!("../../tests/golden/update/gitlab-latest.json");
    let server = FixtureServer::start(vec![("/gh", Reply::ok(github)), ("/gl", Reply::ok(gitlab))]);
    let redirect = format!("{}|{}", server.url("/gh"), server.url("/gl"));
    let (sources, _) = sources_from(Some(&redirect), quick());
    assert_eq!(names(&sources), ["GitHub", "GitLab"]);
    for source in &sources {
        assert_eq!(
            source.latest().unwrap().version,
            semver::Version::new(0, 3, 0)
        );
    }
    assert_eq!((server.requests("/gh"), server.requests("/gl")), (1, 1));
    // Without a separator the override is ignored, so the real HTTPS sources stay.
    let (_, http) = sources_from(Some("no-separator"), quick());
    assert!(
        http.text(&server.url("/gh"), "application/json", 10)
            .is_err()
    );
}

#[test]
fn unit_refused_connections_and_oversized_answers_have_plain_reasons() {
    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/", closed.local_addr().unwrap());
    drop(closed);
    let http = Http::new(quick(), Https::Optional);
    let Err(UpdateError::Network(reason)) = http.text(&url, "application/json", 10) else {
        panic!("a closed port must fail")
    };
    assert!(
        // Windows retries a refused localhost connection until the connect timeout.
        reason == "the connection failed"
            || reason == "the request timed out"
            || reason.starts_with("the connection broke"),
        "{reason}"
    );
    let server = FixtureServer::start(vec![("/big", Reply::ok(vec![b'x'; 100]))]);
    assert_eq!(
        http.text(&server.url("/big"), "text/plain", 10),
        Err(UpdateError::Network("the answer was too large".into()))
    );
}

#[test]
fn unit_streams_report_their_length_and_refuse_errors() {
    let server = FixtureServer::start(vec![
        ("/file", Reply::ok(vec![7_u8; 1234])),
        ("/missing", Reply::status(404)),
    ]);
    let http = Http::new(quick(), Https::Optional);
    let (length, mut body) = http.stream(&server.url("/file")).unwrap();
    assert_eq!(length, Some(1234));
    let mut bytes = Vec::new();
    body.read_to_end(&mut bytes).unwrap();
    assert_eq!(bytes.len(), 1234);
    assert!(matches!(
        http.stream(&server.url("/missing")),
        Err(UpdateError::Status(404))
    ));
}
