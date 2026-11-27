// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:48.854986
//+ Revised: 	2026/11/24 07:48:16.430427
// -----------------------------------------------------------------------------

//! Tests of downloads against a local server: what they share. What is refused and what is
//! transferred are in the modules below.

use super::*;
use crate::signature::{self, hashes::hashes_of, minisign};
use crate::source::{Https, Timeouts};
use std::time::Duration;

use crate::testing::release_server::{FixtureServer, Reply};

fn http() -> Http {
    Http::new(
        Timeouts {
            connect: Duration::from_secs(1),
            total: Duration::from_secs(5),
            idle: Duration::from_secs(2),
        },
        Https::Optional,
    )
}

fn assets(server: &FixtureServer) -> (Asset, Asset) {
    (
        Asset {
            name: "orin".into(),
            url: server.url("/orin"),
        },
        Asset {
            name: "orin.b3".into(),
            url: server.url("/orin.b3"),
        },
    )
}

fn version() -> semver::Version {
    semver::Version::new(0, 3, 0)
}

fn b3(bytes: &[u8]) -> String {
    format!("{}  orin\n", blake3::hash(bytes).to_hex())
}

/// The `.minisig` the test key makes for `bytes` published as `orin`, version 0.3.0.
fn sig(bytes: &[u8]) -> String {
    sig_by(&signature::test_keys().0, &version(), bytes)
}

fn sig_by(secret: &str, version: &semver::Version, bytes: &[u8]) -> String {
    signature::sign_release(secret, version, "orin", &hashes_of(bytes)).unwrap()
}

/// Fetch the fixture's `orin` as version 0.3.0, signed by the test key at `/orin.minisig`.
fn fetch(
    server: &FixtureServer,
    dir: &Path,
    cancel: &Cancel,
    progress: impl FnMut(u64, Option<u64>),
) -> Result<NamedTempFile, UpdateError> {
    with_fixture_download(server, dir, |job| download(&http(), job, cancel, progress))
}

/// [`fetch`], given up on after `limit`.
fn fetch_within(
    server: &FixtureServer,
    dir: &Path,
    limit: Duration,
) -> Result<NamedTempFile, UpdateError> {
    let running = Cancel::default();
    let watch = Watch::new(&running, Instant::now(), limit);
    with_fixture_download(server, dir, |job| {
        download_watched(&http(), job, &watch, |_, _| {})
    })
}

/// Run `fetch` on the fixture's `orin` as version 0.3.0, saved in `dir`, with its `.b3` and the
/// test key's `/orin.minisig` as the proof.
fn with_fixture_download<T>(
    server: &FixtureServer,
    dir: &Path,
    fetch: impl FnOnce(Download) -> T,
) -> T {
    let (asset, checksum) = assets(server);
    let signature = Asset {
        name: "orin.minisig".into(),
        url: server.url("/orin.minisig"),
    };
    let keys = [signature::test_keys().1];
    let version = version();
    let proof = Proof {
        checksum: &checksum,
        signature: &signature,
        version: &version,
        keys: &keys,
    };
    fetch(Download {
        asset: &asset,
        proof,
        dir,
    })
}

fn files_in(dir: &Path) -> usize {
    std::fs::read_dir(dir).map_or(0, |entries| entries.count())
}

mod refusals;
mod transfer;
