// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 13:03:45.609404
//+ Revised: 	2026/11/25 19:51:00.482521
// -----------------------------------------------------------------------------

//! The HTTP client the update checks and downloads share, and how its failures read.

use super::{Timeouts, proxy};
use crate::release::UpdateError;
use std::{
    io::{self, Read},
    time::Duration,
};

/// Which URLs the client may fetch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Https {
    /// Only `https://` URLs, as every release build asks the forges.
    Required,
    /// Plain `http://` too, only for the debug-build test override and tests.
    Optional,
}

/// The one HTTP client the updater uses. Requests carry only the URL, `Accept`, and
/// `User-Agent: Orin/<version>`: no identifier, so the "no telemetry" promise holds.
#[derive(Clone)]
pub struct Http {
    check: ureq::Agent,
    download: ureq::Agent,
}

impl Http {
    /// `https` is relaxed only for the debug-build test override.
    pub fn new(timeouts: Timeouts, https: Https) -> Self {
        let https_only = https == Https::Required;
        let agent = |total: Option<Duration>, idle: Option<Duration>| {
            ureq::Agent::config_builder()
                .https_only(https_only)
                .http_status_as_error(false)
                .user_agent(format!("Orin/{}", env!("CARGO_PKG_VERSION")))
                .timeout_connect(Some(timeouts.connect))
                .timeout_global(total)
                .timeout_per_read(idle)
                .build()
                .new_agent()
        };
        Self {
            check: agent(Some(timeouts.total), None),
            download: agent(None, Some(timeouts.idle)),
        }
    }

    /// GET `url` as text of at most `limit` bytes.
    pub fn text(&self, url: &str, accept: &str, limit: u64) -> Result<String, UpdateError> {
        proxy::check()?;
        let mut response = self
            .check
            .get(url)
            .header("Accept", accept)
            .call()
            .map_err(network)?;
        expect_ok(response.status().as_u16())?;
        response
            .body_mut()
            .with_config()
            .limit(limit)
            .read_to_string()
            .map_err(network)
    }

    /// GET `url` for streaming: its declared length and a reader with no overall time limit.
    pub fn stream(&self, url: &str) -> Result<(Option<u64>, impl Read + use<>), UpdateError> {
        proxy::check()?;
        let response = self
            .download
            .get(url)
            .header("Accept", "application/octet-stream")
            .call()
            .map_err(network)?;
        expect_ok(response.status().as_u16())?;
        let length = response.body().content_length();
        Ok((length, response.into_body().into_reader()))
    }
}

fn expect_ok(status: u16) -> Result<(), UpdateError> {
    if status == 200 {
        Ok(())
    } else {
        Err(UpdateError::Status(status))
    }
}

/// Why reading a download failed. The HTTP client hands its own errors (a stalled server, a broken
/// secure connection) over as [`io::Error`]s of no particular kind, so they are unwrapped first.
pub(crate) fn read_failure(error: io::Error) -> UpdateError {
    match error.downcast::<ureq::Error>() {
        Ok(error) => network(error),
        Err(error) => UpdateError::Network(format!("the download broke off ({})", error.kind())),
    }
}

/// A short reason without URLs or headers, so nothing private reaches logs or the screen.
fn network(error: ureq::Error) -> UpdateError {
    UpdateError::Network(match error {
        ureq::Error::Timeout(_) => "the request timed out".into(),
        ureq::Error::HostNotFound => "the server couldn't be found".into(),
        ureq::Error::ConnectionFailed => "the connection failed".into(),
        ureq::Error::BodyExceedsLimit(_) => "the answer was too large".into(),
        ureq::Error::RequireHttpsOnly(_) => "the server didn't use HTTPS".into(),
        ureq::Error::Io(error) => format!("the connection broke ({})", error.kind()),
        ureq::Error::Tls(_) | ureq::Error::Rustls(_) => "the secure connection failed".into(),
        _ => "the request failed".into(),
    })
}
