// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:28:00.411709
//+ Revised: 	2026/11/29 23:28:00.411709
// -----------------------------------------------------------------------------

//! The HTTP client every network service of Orin builds on: the updater and the Orin account. They
//! share the timeouts, the rule that only HTTPS is fetched, the check of the proxy variables, and
//! the sentences a failure reads as, so both say the same thing about the same fault.
//!
//! Requests carry only what each caller adds and `User-Agent: Orin/<version>`: no identifier, so
//! the "no telemetry" promise holds.

mod failure;
pub mod proxy;

pub use failure::{failure, read_failure};

use std::time::Duration;

/// Which URLs the client may fetch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Https {
    /// Only `https://` URLs, as every release build asks.
    Required,
    /// Plain `http://` too, only for the debug-build overrides and tests.
    Optional,
}

/// How long a request may take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Timeouts {
    pub connect: Duration,
    /// For a whole request and its answer.
    pub total: Duration,
    /// For a download: the longest wait for the next bytes.
    pub idle: Duration,
}

impl Default for Timeouts {
    fn default() -> Self {
        Self {
            connect: Duration::from_secs(10),
            total: Duration::from_secs(30),
            idle: Duration::from_secs(60),
        }
    }
}

/// Which of the [`Timeouts`] bound a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Budget {
    /// The whole request and answer within `total`: a check or an account call.
    Whole,
    /// No overall limit, but never more than `idle` without bytes: a download.
    PerRead,
}

/// The agent the services use: statuses come back as answers (the caller reads them), and the
/// limits are those `budget` picks from `timeouts`.
pub fn agent(timeouts: Timeouts, https: Https, budget: Budget) -> ureq::Agent {
    let (total, idle) = match budget {
        Budget::Whole => (Some(timeouts.total), None),
        Budget::PerRead => (None, Some(timeouts.idle)),
    };
    ureq::Agent::config_builder()
        .https_only(https == Https::Required)
        .http_status_as_error(false)
        .user_agent(format!("Orin/{}", env!("CARGO_PKG_VERSION")))
        .timeout_connect(Some(timeouts.connect))
        .timeout_global(total)
        .timeout_per_read(idle)
        .build()
        .new_agent()
}
