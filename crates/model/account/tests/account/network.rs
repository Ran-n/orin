// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 23:27:59.596291
//+ Revised: 	2026/11/29 23:27:59.596291
// -----------------------------------------------------------------------------

//! Where requests go: a release build's HTTPS rule refuses plain HTTP before sending anything.

use super::{PASSWORD, credentials};
use orin_account::{AccountClient, AccountError, Endpoint, testing::FakeService};
use orin_http::Https;

#[test]
fn integration_plain_http_is_refused_under_a_release_build_s_rule() {
    let service = FakeService::start();
    let release = Endpoint::at(service.url(), Https::Required);
    let error = AccountClient::new(&release)
        .sign_in(&credentials("orin_user", PASSWORD))
        .unwrap_err();
    assert_eq!(
        error,
        AccountError::Unreachable("the server didn't use HTTPS".into())
    );
    assert_eq!(service.requests(), 0, "nothing was sent over plain HTTP");
}
