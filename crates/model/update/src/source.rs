// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/12 22:43:37.670549
//+ Revised: 	2026/11/25 19:50:56.708207
// -----------------------------------------------------------------------------

//! Where Orin asks for the latest release: GitHub and GitLab, both on every check.

mod http;
mod proxy;

pub(crate) use http::read_failure;
pub use http::{Http, Https};

use super::release::{Release, UpdateError, parse_github, parse_gitlab};
use std::time::Duration;

pub const GITHUB_LATEST: &str = "https://api.github.com/repos/Ran-n/orin/releases/latest";
pub const GITLAB_LATEST: &str =
    "https://gitlab.com/api/v4/projects/Ran-n%2Forin/releases/permalink/latest";
/// The largest release description accepted; real ones are a few KiB.
const MAX_RELEASE_JSON: u64 = 1024 * 1024;

/// A place that knows the latest release (Strategy pattern, so checks are testable with fakes).
pub trait ReleaseSource {
    fn name(&self) -> &'static str;
    fn latest(&self) -> Result<Release, UpdateError>;
}

/// How long a request may take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Timeouts {
    pub connect: Duration,
    /// For a whole release check.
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

pub struct GitHub {
    pub url: String,
    pub http: Http,
}

impl ReleaseSource for GitHub {
    fn name(&self) -> &'static str {
        "GitHub"
    }

    fn latest(&self) -> Result<Release, UpdateError> {
        let json = self
            .http
            .text(&self.url, "application/vnd.github+json", MAX_RELEASE_JSON)?;
        parse_github(&json)
    }
}

pub struct GitLab {
    pub url: String,
    pub http: Http,
}

impl ReleaseSource for GitLab {
    fn name(&self) -> &'static str {
        "GitLab"
    }

    fn latest(&self) -> Result<Release, UpdateError> {
        let json = self
            .http
            .text(&self.url, "application/json", MAX_RELEASE_JSON)?;
        parse_gitlab(&json)
    }
}

/// The sources in the order they are asked, and the client their downloads use.
///
/// Debug builds honour `ORIN_UPDATE_SOURCES=<github-url>|<gitlab-url>` so tests can serve
/// releases locally; a release build always asks the real forges over HTTPS.
pub fn sources(timeouts: Timeouts) -> (Vec<Box<dyn ReleaseSource + Send + Sync>>, Http) {
    let redirect = cfg!(debug_assertions)
        .then(|| std::env::var("ORIN_UPDATE_SOURCES").ok())
        .flatten();
    sources_from(redirect.as_deref(), timeouts)
}

/// [`sources`] with the override passed in: `Some("<github-url>|<gitlab-url>")` points both
/// sources elsewhere and allows plain HTTP; anything without a `|` is ignored.
fn sources_from(
    redirect: Option<&str>,
    timeouts: Timeouts,
) -> (Vec<Box<dyn ReleaseSource + Send + Sync>>, Http) {
    let redirected = redirect.and_then(split_redirect);
    let https = match redirected {
        Some(_) => Https::Optional,
        None => Https::Required,
    };
    let http = Http::new(timeouts, https);
    let (github, gitlab) =
        redirected.unwrap_or_else(|| (GITHUB_LATEST.into(), GITLAB_LATEST.into()));
    (forge_sources(github, gitlab, &http), http)
}

/// The two forges' URLs from an override `<github-url>|<gitlab-url>`; `None` without a `|`.
fn split_redirect(value: &str) -> Option<(String, String)> {
    let (github, gitlab) = value.split_once('|')?;
    Some((github.to_owned(), gitlab.to_owned()))
}

/// One source per forge, GitHub first, all sharing `http`.
fn forge_sources(
    github: String,
    gitlab: String,
    http: &Http,
) -> Vec<Box<dyn ReleaseSource + Send + Sync>> {
    let sources: Vec<Box<dyn ReleaseSource + Send + Sync>> = vec![
        Box::new(GitHub {
            url: github,
            http: http.clone(),
        }),
        Box::new(GitLab {
            url: gitlab,
            http: http.clone(),
        }),
    ];
    sources
}

#[cfg(test)]
mod tests;
