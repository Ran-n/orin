// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 18:04:22.449864
//+ Revised: 	2026/11/25 19:51:00.539669
// -----------------------------------------------------------------------------

//! The proxy variables, checked before any request: with none it can read, the HTTP client connects
//! directly, which shows the address the proxy was set to hide.

use crate::release::UpdateError;
use std::{
    env,
    ffi::{OsStr, OsString},
};

/// Every variable the HTTP client looks in, in its order.
const VARIABLES: [&str; 6] = [
    "ALL_PROXY",
    "all_proxy",
    "HTTPS_PROXY",
    "https_proxy",
    "HTTP_PROXY",
    "http_proxy",
];

/// Refuses when the proxy the environment names can't be used.
pub(super) fn check() -> Result<(), UpdateError> {
    check_in(|variable| env::var_os(variable))
}

/// One readable variable is enough: the HTTP client goes on to it past the others. An empty one says
/// nothing. The refusal names the variable only: its value may hold a password.
fn check_in(value: impl Fn(&str) -> Option<OsString>) -> Result<(), UpdateError> {
    let named: Vec<(&str, OsString)> = VARIABLES
        .into_iter()
        .filter_map(|variable| Some((variable, value(variable)?)))
        .filter(|(_, value)| !value.is_empty())
        .collect();
    match named.first() {
        Some((variable, _)) if !named.iter().any(|(_, value)| is_readable(value)) => Err(
            UpdateError::Network(format!("{variable} doesn't name a proxy Orin can use")),
        ),
        _ => Ok(()),
    }
}

fn is_readable(proxy: &OsStr) -> bool {
    proxy
        .to_str()
        .is_some_and(|proxy| ureq::Proxy::new(proxy).is_ok())
}

#[cfg(test)]
mod tests;
