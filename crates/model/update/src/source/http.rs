/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/18 13:03:45.609404
+ Revised: 	2026/12/27 03:56:45.139085
*/

//! The HTTP client the update checks and downloads share, built on `orin-http`, and how its
//! failures read.

use crate::error::{NetworkFault, UpdateError};
use orin_http::{Budget, agent, proxy};
pub use orin_http::{Https, Timeouts};
use std::io::{self, Read};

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
        Self {
            check: agent(timeouts, https, Budget::Whole),
            download: agent(timeouts, https, Budget::PerRead),
        }
    }

    /// GET `url` as text of at most `limit` bytes.
    pub fn text(&self, url: &str, accept: &str, limit: u64) -> Result<String, UpdateError> {
        proxy::check().map_err(refused_proxy)?;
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
        proxy::check().map_err(refused_proxy)?;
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

/// A proxy that can't be used, in `orin-http`'s words, which name the variable that sets it.
fn refused_proxy(refused: proxy::Unusable) -> UpdateError {
    UpdateError::Network(refused.into())
}

/// Why reading a download failed.
pub(crate) fn read_failure(error: io::Error) -> UpdateError {
    UpdateError::Network(NetworkFault::of_reading(error))
}

/// A short reason without URLs or headers, so nothing private reaches logs or the screen.
fn network(error: ureq::Error) -> UpdateError {
    UpdateError::Network(error.into())
}
