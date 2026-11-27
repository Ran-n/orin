// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/12 22:43:38.534086
//+ Revised: 	2026/11/18 18:40:19.419346
// -----------------------------------------------------------------------------

//! The real HTTP sources against a local server: parsing, falling back, and timing out.

use orin_update::testing::release_server::{FixtureServer, Reply};
use orin_update::{
    check::{UpdateStatus, check},
    source::{GitHub, GitLab, Http, Https, ReleaseSource, Timeouts},
};
use std::time::{Duration, Instant};

const GITHUB: &str = include_str!("golden/update/github-latest.json");
const GITLAB: &str = include_str!("golden/update/gitlab-latest.json");

fn http() -> Http {
    Http::new(
        Timeouts {
            connect: Duration::from_secs(1),
            total: Duration::from_secs(1),
            idle: Duration::from_secs(1),
        },
        Https::Optional,
    )
}

fn sources(server: &FixtureServer) -> Vec<Box<dyn ReleaseSource + Send + Sync>> {
    vec![
        Box::new(GitHub {
            url: server.url("/github"),
            http: http(),
        }),
        Box::new(GitLab {
            url: server.url("/gitlab"),
            http: http(),
        }),
    ]
}

fn run(server: &FixtureServer) -> UpdateStatus {
    check(
        &sources(server),
        &semver::Version::new(0, 2, 0),
        Some("linux-x86_64"),
        None,
    )
}

fn offered_by(status: &UpdateStatus) -> Option<String> {
    match status {
        UpdateStatus::Available { asset, .. } => Some(asset.url.clone()),
        _ => None,
    }
}

#[test]
fn integration_both_forges_are_asked_and_github_serves_a_release_both_have() {
    let server = FixtureServer::start(vec![
        ("/github", Reply::ok(GITHUB)),
        ("/gitlab", Reply::ok(GITLAB)),
    ]);
    let url = offered_by(&run(&server)).expect("0.3.0 is offered");
    assert!(url.starts_with("https://github.com/"), "{url}");
    assert_eq!(server.requests("/github"), 1);
    assert_eq!(server.requests("/gitlab"), 1);
}

#[test]
fn integration_a_release_only_gitlab_reports_is_still_offered() {
    // GitHub answers, but with an older release: as if the newest had been hidden there.
    let older = GITHUB.replace("0.3.0", "0.2.5");
    let server = FixtureServer::start(vec![
        ("/github", Reply::ok(older)),
        ("/gitlab", Reply::ok(GITLAB)),
    ]);
    let status = run(&server);
    assert_eq!(status.offered(), Some(&semver::Version::new(0, 3, 0)));
    let url = offered_by(&status).unwrap_or_default();
    assert!(url.starts_with("https://gitlab.com/"), "{url}");
}

#[test]
fn integration_rate_limits_and_server_errors_fall_back_to_gitlab() {
    for status in [403, 429, 500] {
        let server = FixtureServer::start(vec![
            ("/github", Reply::status(status)),
            ("/gitlab", Reply::ok(GITLAB)),
        ]);
        let url = offered_by(&run(&server)).unwrap_or_default();
        assert!(url.starts_with("https://gitlab.com/"), "{status}: {url}");
        assert_eq!(server.requests("/gitlab"), 1);
    }
}

#[test]
fn integration_unparsable_github_answer_falls_back() {
    let server = FixtureServer::start(vec![
        ("/github", Reply::ok("<html>maintenance</html>")),
        ("/gitlab", Reply::ok(GITLAB)),
    ]);
    assert!(offered_by(&run(&server)).is_some());
}

#[test]
fn integration_a_hanging_source_times_out_and_both_failures_are_reported() {
    let server = FixtureServer::start(vec![
        ("/github", Reply::hang()),
        ("/gitlab", Reply::status(503)),
    ]);
    let started = Instant::now();
    let status = run(&server);
    assert!(
        started.elapsed() < Duration::from_secs(10),
        "{:?}",
        started.elapsed()
    );
    assert_eq!(
        status.message("x"),
        "Couldn't check for updates: GitHub: the request timed out; GitLab: the server answered 503."
    );
}

/// The headers every update request may carry; anything else could identify the user.
const STANDARD_HEADERS: [&str; 4] = ["host", "accept", "user-agent", "accept-encoding"];

/// A server holding both forges' releases, after one update check against it.
fn checked_server() -> FixtureServer {
    let server = FixtureServer::start(vec![
        ("/github", Reply::ok(GITHUB)),
        ("/gitlab", Reply::ok(GITLAB)),
    ]);
    run(&server);
    server
}

/// The value of the `wanted` header the server got at `path`.
fn header(server: &FixtureServer, path: &str, wanted: &str) -> Option<String> {
    server
        .headers(path)
        .into_iter()
        .find(|(name, _)| name == wanted)
        .map(|(_, value)| value)
}

#[test]
fn integration_a_check_asks_each_forge_once() {
    let server = checked_server();
    assert_eq!(server.total_requests(), 2, "one request to each forge");
}

#[test]
fn integration_requests_carry_no_identifying_headers() {
    let server = checked_server();
    for path in ["/github", "/gitlab"] {
        let headers = server.headers(path);
        for (name, _) in &headers {
            assert!(
                STANDARD_HEADERS.contains(&name.as_str()),
                "unexpected header {name} to {path}: {headers:?}"
            );
        }
    }
}

#[test]
fn integration_requests_name_only_orin_and_its_version() {
    let server = checked_server();
    let agent = format!("Orin/{}", env!("CARGO_PKG_VERSION"));
    for path in ["/github", "/gitlab"] {
        assert_eq!(
            header(&server, path, "user-agent"),
            Some(agent.clone()),
            "{path}"
        );
    }
}

#[test]
fn integration_github_is_asked_for_its_json() {
    let server = checked_server();
    assert_eq!(
        header(&server, "/github", "accept").as_deref(),
        Some("application/vnd.github+json")
    );
}
