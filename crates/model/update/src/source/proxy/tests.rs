// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 18:04:22.508454
//+ Revised: 	2026/11/27 11:45:35.555926
// -----------------------------------------------------------------------------

//! Tests for which proxy variables are refused.

use super::check_in;
use crate::release::UpdateError;
use std::ffi::OsString;

fn check(set: &[(&str, &str)]) -> Result<(), UpdateError> {
    check_in(|variable| {
        set.iter()
            .find(|(name, _)| *name == variable)
            .map(|(_, value)| OsString::from(value))
    })
}

#[test]
fn unit_every_scheme_the_client_knows_is_allowed() {
    for scheme in [
        "http", "https", "socks", "socks4", "socks4a", "socks5", "socks5h",
    ] {
        let proxy = format!("{scheme}://127.0.0.1:9050");
        assert_eq!(check(&[("ALL_PROXY", &proxy)]), Ok(()), "{scheme}");
    }
}

#[test]
fn unit_no_proxy_and_an_empty_one_are_allowed() {
    assert_eq!(check(&[]), Ok(()));
    assert_eq!(check(&[("ALL_PROXY", "")]), Ok(()));
}

#[test]
fn regression_a_proxy_the_client_can_read_is_enough() {
    // An unreadable `ALL_PROXY` meant for another program refused every check, though the client
    // goes on to the next variable and through that proxy.
    let readable = ("HTTPS_PROXY", "http://127.0.0.1:3128");
    let unreadable = ("ALL_PROXY", "tor://127.0.0.1:9050");
    assert_eq!(check(&[unreadable, readable]), Ok(()));
}

#[test]
fn unit_the_refusal_names_the_first_variable_that_says_anything() {
    let unreadable = ("http_proxy", "tor://127.0.0.1:9050");
    let error = check(&[("ALL_PROXY", ""), unreadable]).unwrap_err();
    assert!(error.to_string().starts_with("http_proxy "), "{error}");
}

#[test]
fn unit_the_refusal_never_repeats_the_password() {
    // Put together here, so no line of the source looks like a URL with a password in it.
    let with_password = format!("tor://someone:{}@127.0.0.1:9050", "hunter2");
    let error = check(&[("HTTPS_PROXY", with_password.as_str())]).unwrap_err();
    assert_eq!(
        error.to_string(),
        "HTTPS_PROXY doesn't name a proxy Orin can use"
    );
}
