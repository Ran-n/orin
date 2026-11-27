// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 13:03:44.309190
//+ Revised: 	2026/11/24 07:48:16.678877
// -----------------------------------------------------------------------------

//! Downloads that succeed or stop early: the bytes, the size and time limits, cancel, and the
//! cleanup of a file that doesn't finish.

use super::*;

#[test]
fn unit_good_download_verifies() {
    let binary = vec![7_u8; 300_000];
    let server = FixtureServer::start(vec![
        ("/orin.b3", Reply::ok(b3(&binary))),
        ("/orin.minisig", Reply::ok(sig(&binary))),
        ("/orin", Reply::ok(binary.clone())),
    ]);
    let dir = tempfile::tempdir().unwrap();
    let file = fetch(&server, dir.path(), &Cancel::default(), |_, _| {}).unwrap();
    assert_eq!(std::fs::read(file.path()).unwrap(), binary);
    assert!(
        file.path()
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with(PREFIX)
    );
}

#[test]
fn unit_checksum_mismatch_deletes_file() {
    let server = FixtureServer::start(vec![
        ("/orin.b3", Reply::ok(b3(b"something else"))),
        ("/orin.minisig", Reply::ok(sig(b"something else"))),
        ("/orin", Reply::ok(vec![1_u8; 1000])),
    ]);
    let dir = tempfile::tempdir().unwrap();
    let result = fetch(&server, dir.path(), &Cancel::default(), |_, _| {});
    assert_eq!(result.unwrap_err(), UpdateError::Checksum);
    assert_eq!(files_in(dir.path()), 0, "the rejected download is deleted");
}

#[test]
fn unit_oversize_is_refused() {
    let server = FixtureServer::start(vec![
        ("/orin.b3", Reply::ok(b3(b"x"))),
        ("/orin.minisig", Reply::ok(sig(b"x"))),
        (
            "/orin",
            Reply::ok(b"x".to_vec()).declaring_length(MAX_DOWNLOAD + 1),
        ),
    ]);
    let dir = tempfile::tempdir().unwrap();
    let result = fetch(&server, dir.path(), &Cancel::default(), |_, _| {});
    assert_eq!(result.unwrap_err(), UpdateError::TooLarge(200));
    assert_eq!(files_in(dir.path()), 0);
}

#[test]
fn unit_cancel_stops_and_cleans() {
    let binary = vec![3_u8; 1_000_000];
    let server = FixtureServer::start(vec![
        ("/orin.b3", Reply::ok(b3(&binary))),
        ("/orin.minisig", Reply::ok(sig(&binary))),
        ("/orin", Reply::ok(binary)),
    ]);
    let dir = tempfile::tempdir().unwrap();
    let cancel = Cancel::default();
    let result = fetch(&server, dir.path(), &cancel, |read, _| {
        if read > 100_000 {
            assert!(cancel.request());
        }
    });
    assert_eq!(result.unwrap_err(), UpdateError::Cancelled);
    assert_eq!(files_in(dir.path()), 0);
}

#[test]
fn unit_a_download_slower_than_the_limit_is_abandoned_and_cleaned() {
    let binary = vec![5_u8; 64 * 1024 * 4];
    let server = FixtureServer::start(vec![
        ("/orin.b3", Reply::ok(b3(&binary))),
        ("/orin.minisig", Reply::ok(sig(&binary))),
        ("/orin", Reply::ok(binary).paced(Duration::from_millis(30))),
    ]);
    let dir = tempfile::tempdir().unwrap();
    let result = fetch_within(&server, dir.path(), Duration::from_millis(1));
    assert!(
        matches!(&result, Err(UpdateError::Network(reason)) if reason.contains("took longer")),
        "{result:?}"
    );
    assert_eq!(files_in(dir.path()), 0);
}

#[test]
fn unit_a_truncated_body_is_never_kept() {
    let binary = b"the start of a binary".to_vec();
    let length = binary.len() as u64 + 1_000;
    let server = FixtureServer::start(vec![
        ("/orin.b3", Reply::ok(b3(&binary))),
        ("/orin.minisig", Reply::ok(sig(&binary))),
        ("/orin", Reply::ok(binary).declaring_length(length)),
    ]);
    let dir = tempfile::tempdir().unwrap();
    let result = fetch(&server, dir.path(), &Cancel::default(), |_, _| {});
    assert!(result.is_err(), "a short body is refused");
    assert_eq!(files_in(dir.path()), 0);
}

#[test]
fn unit_progress_reaches_total() {
    let binary = vec![9_u8; 250_000];
    let server = FixtureServer::start(vec![
        ("/orin.b3", Reply::ok(b3(&binary))),
        ("/orin.minisig", Reply::ok(sig(&binary))),
        ("/orin", Reply::ok(binary.clone())),
    ]);
    let dir = tempfile::tempdir().unwrap();
    let mut last = (0, None);
    fetch(&server, dir.path(), &Cancel::default(), |read, total| {
        assert!(read >= last.0, "progress only grows");
        last = (read, total);
    })
    .unwrap();
    assert_eq!(last, (250_000, Some(250_000)));
}

#[test]
fn unit_uppercase_checksum_accepted() {
    let binary = b"orin binary".to_vec();
    let server = FixtureServer::start(vec![
        ("/orin.b3", Reply::ok(b3(&binary).to_uppercase())),
        ("/orin.minisig", Reply::ok(sig(&binary))),
        ("/orin", Reply::ok(binary)),
    ]);
    let dir = tempfile::tempdir().unwrap();
    assert!(fetch(&server, dir.path(), &Cancel::default(), |_, _| {}).is_ok());
}

#[test]
fn regression_a_server_that_stops_sending_is_reported_as_timed_out() {
    // The client reports the stall as an error of kind "other", which used to be shown as is.
    let binary = vec![6_u8; 300_000];
    let server = FixtureServer::start(vec![
        ("/orin.b3", Reply::ok(b3(&binary))),
        ("/orin.minisig", Reply::ok(sig(&binary))),
        ("/orin", Reply::ok(binary).stalling_after(100_000)),
    ]);
    let dir = tempfile::tempdir().unwrap();
    let result = fetch(&server, dir.path(), &Cancel::default(), |_, _| {});
    assert_eq!(
        result.unwrap_err(),
        UpdateError::Network("the request timed out".into())
    );
    assert_eq!(files_in(dir.path()), 0);
}
