// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 13:03:43.954979
//+ Revised: 	2026/11/24 07:48:16.555026
// -----------------------------------------------------------------------------

//! Downloads refused before or after the bytes arrive: a checksum or signature that doesn't hold.

use super::*;

#[test]
fn unit_malformed_checksum_file_is_refused_before_downloading() {
    let server = FixtureServer::start(vec![("/orin.b3", Reply::ok("not a hash\n"))]);
    let dir = tempfile::tempdir().unwrap();
    let result = fetch(&server, dir.path(), &Cancel::default(), |_, _| {});
    assert_eq!(result.unwrap_err(), UpdateError::Parse("the checksum"));
    assert_eq!(server.requests("/orin"), 0);
}

#[test]
fn unit_a_release_signed_by_someone_else_is_refused_before_downloading() {
    let binary = b"a build from whoever controls the server".to_vec();
    let stranger = sig_by(&"09".repeat(32), &version(), &binary);
    let server = FixtureServer::start(vec![
        ("/orin.b3", Reply::ok(b3(&binary))),
        ("/orin.minisig", Reply::ok(stranger)),
        ("/orin", Reply::ok(binary)),
    ]);
    let dir = tempfile::tempdir().unwrap();
    let result = fetch(&server, dir.path(), &Cancel::default(), |_, _| {});
    assert_eq!(result.unwrap_err(), UpdateError::Signature);
    assert_eq!(server.requests("/orin"), 0, "nothing unsigned is fetched");
    assert_eq!(files_in(dir.path()), 0);
}

#[test]
fn unit_a_genuine_signature_for_other_bytes_or_another_version_is_refused() {
    let binary = b"the binary the server sends".to_vec();
    // Signed by the release key, but for an older build's bytes.
    let server = FixtureServer::start(vec![
        ("/orin.b3", Reply::ok(b3(&binary))),
        ("/orin.minisig", Reply::ok(sig(b"an older, genuine build"))),
        ("/orin", Reply::ok(binary.clone())),
    ]);
    let dir = tempfile::tempdir().unwrap();
    let result = fetch(&server, dir.path(), &Cancel::default(), |_, _| {});
    assert_eq!(result.unwrap_err(), UpdateError::Signature);
    // The right bytes, signed as version 0.2.0 and offered as 0.3.0.
    let (secret, _) = signature::test_keys();
    let older = sig_by(&secret, &semver::Version::new(0, 2, 0), &binary);
    server.route("/orin.minisig", Reply::ok(older));
    let result = fetch(&server, dir.path(), &Cancel::default(), |_, _| {});
    assert_eq!(result.unwrap_err(), UpdateError::Signature);
    assert_eq!(server.requests("/orin"), 0);
}

#[test]
fn unit_a_missing_or_unreadable_signature_is_refused() {
    let binary = b"orin binary".to_vec();
    let server = FixtureServer::start(vec![
        ("/orin.b3", Reply::ok(b3(&binary))),
        ("/orin", Reply::ok(binary.clone())),
    ]);
    let dir = tempfile::tempdir().unwrap();
    let result = fetch(&server, dir.path(), &Cancel::default(), |_, _| {});
    assert!(result.is_err(), "no signature, no install");
    // Text that isn't a signature, and Orin 0.3.0's older format, which is no longer read.
    let (secret, _) = signature::test_keys();
    let statement = signature::bridge::statement(&version(), "orin", &hashes_of(&binary).checksum);
    let old_format = signature::bridge::sign(&secret, &statement).unwrap();
    for unreadable in ["not a signature\n".to_owned(), old_format] {
        server.route("/orin.minisig", Reply::ok(unreadable));
        let result = fetch(&server, dir.path(), &Cancel::default(), |_, _| {});
        assert_eq!(result.unwrap_err(), UpdateError::Parse("the signature"));
    }
    assert_eq!(server.requests("/orin"), 0);
    assert_eq!(files_in(dir.path()), 0);
}

#[test]
fn unit_a_download_the_signature_does_not_cover_is_deleted() {
    // The comment and checksum are right, but the signature is over other bytes. Only the
    // key's holder could publish this; the downloaded file is still checked on its own.
    let binary = b"the binary the server sends".to_vec();
    let (secret, _) = signature::test_keys();
    let comment = minisign::comment(&version(), "orin", &hashes_of(&binary).checksum);
    let other = hashes_of(b"other bytes").prehash;
    let server = FixtureServer::start(vec![
        ("/orin.b3", Reply::ok(b3(&binary))),
        (
            "/orin.minisig",
            Reply::ok(minisign::sign(&secret, &comment, &other).unwrap()),
        ),
        ("/orin", Reply::ok(binary)),
    ]);
    let dir = tempfile::tempdir().unwrap();
    let result = fetch(&server, dir.path(), &Cancel::default(), |_, _| {});
    assert_eq!(result.unwrap_err(), UpdateError::Signature);
    assert_eq!(server.requests("/orin"), 1);
    assert_eq!(files_in(dir.path()), 0, "the rejected download is deleted");
}
