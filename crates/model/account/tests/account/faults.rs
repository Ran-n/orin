// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:59.525173
//+ Revised: 	2026/11/29 23:27:59.525173
// -----------------------------------------------------------------------------

//! A service that answers badly: a rate limit with its wait, one that is busy or broken, a hung
//! server, an answer cut off, one too large and one that isn't the service's.

use super::{PASSWORD, credentials, service};
use orin_account::{AccountClient, AccountError, Code, testing::Fault};
use orin_http::Timeouts;
use std::time::{Duration, Instant};

const SIGN_IN: &str = "POST /v1/sessions";

fn fail_sign_in(fault: Fault) -> AccountError {
    let (service, client) = service();
    service.add_account("orin_user", PASSWORD);
    service.fail(SIGN_IN, fault);
    client
        .sign_in(&credentials("orin_user", PASSWORD))
        .unwrap_err()
}

#[test]
fn integration_a_rate_limit_says_how_long_to_wait() {
    let error = fail_sign_in(Fault::Answer {
        status: 429,
        code: "too_many_attempts",
        retry_after: Some(120),
    });
    assert_eq!(
        error,
        AccountError::TooManyAttempts {
            retry_after: Some(120)
        }
    );
    assert_eq!(
        error.sentence(),
        "Too many attempts. Try again in 2 minutes."
    );
}

#[test]
fn integration_a_busy_or_broken_service_is_named() {
    let busy = Fault::Answer {
        status: 503,
        code: "busy",
        retry_after: None,
    };
    assert_eq!(fail_sign_in(busy), AccountError::Service(Code::Busy));
    let closed = Fault::Answer {
        status: 403,
        code: "registration_closed",
        retry_after: None,
    };
    assert_eq!(
        fail_sign_in(closed),
        AccountError::Service(Code::RegistrationClosed)
    );
}

#[test]
fn integration_a_code_this_orin_doesnt_know_is_unexpected() {
    let newer = Fault::Answer {
        status: 451,
        code: "something_newer",
        retry_after: None,
    };
    let error = fail_sign_in(newer);
    assert_eq!(
        error,
        AccountError::Unexpected {
            status: 451,
            code: "something_newer".into()
        }
    );
}

#[test]
fn integration_a_hung_server_gives_up_within_the_timeout() {
    let (service, _) = service();
    service.fail(SIGN_IN, Fault::Hang);
    let quick = Timeouts {
        connect: Duration::from_secs(2),
        total: Duration::from_millis(500),
        idle: Duration::from_millis(500),
    };
    let client = AccountClient::with_timeouts(&service.endpoint(), quick);
    let started = Instant::now();
    let error = client
        .sign_in(&credentials("orin_user", PASSWORD))
        .unwrap_err();
    assert!(
        matches!(error, AccountError::Unreachable(ref reason) if reason.contains("timed out")),
        "{error:?}"
    );
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[test]
fn integration_a_cut_off_answer_reads_as_unreachable() {
    let error = fail_sign_in(Fault::CutOff);
    assert!(matches!(error, AccountError::Unreachable(_)), "{error:?}");
}

#[test]
fn integration_an_oversized_or_garbled_answer_is_unreadable() {
    assert_eq!(fail_sign_in(Fault::Oversized), AccountError::Unreadable);
    assert_eq!(
        fail_sign_in(Fault::Garbled),
        AccountError::Unexpected {
            status: 200,
            code: String::new()
        }
    );
}

#[test]
fn integration_a_server_that_isn_t_there_is_unreachable() {
    let address = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.local_addr().unwrap()
    };
    let endpoint =
        orin_account::Endpoint::at(&format!("http://{address}"), orin_http::Https::Optional);
    let error = AccountClient::new(&endpoint)
        .sign_in(&credentials("orin_user", PASSWORD))
        .unwrap_err();
    assert!(matches!(error, AccountError::Unreachable(_)), "{error:?}");
    assert_eq!(
        error.sentence(),
        "Orin's account service can't be reached. Orin works without it."
    );
}
