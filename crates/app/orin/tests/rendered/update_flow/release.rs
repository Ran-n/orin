// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:50.877444
//+ Revised: 	2026/11/26 10:09:43.502586
// -----------------------------------------------------------------------------

//! The fixture release: its assets, checksums, signatures, and the server offering it.

use super::*;
use crate::rendered::fixture::TEST_BINARY_ENV;

/// The next minor version after the running one, as the fixture release offers it.
pub fn next_version() -> String {
    let current = semver::Version::parse(env!("CARGO_PKG_VERSION")).unwrap();
    semver::Version::new(current.major, current.minor + 1, 0).to_string()
}

/// The release's asset for this system, named by the updater's own rule.
pub(super) fn asset() -> String {
    let version = semver::Version::parse(&next_version()).unwrap();
    orin_update::target::asset_name(&version, TARGET)
}

/// A GitHub-shaped `releases/latest` answer whose downloads point back at `server`.
pub(super) fn github_release(server: &FixtureServer) -> String {
    let asset = asset();
    json!({
        "tag_name": format!("v{}", next_version()),
        "html_url": server.url("/release"),
        "assets": [
            {"name": asset, "browser_download_url": server.url("/asset")},
            {"name": format!("{asset}.b3"), "browser_download_url": server.url("/asset.b3")},
            {"name": format!("{asset}.minisig"), "browser_download_url": server.url("/asset.minisig")},
        ],
    })
    .to_string()
}

pub(super) fn gitlab_release(server: &FixtureServer) -> String {
    let asset = asset();
    json!({
        "tag_name": format!("v{}", next_version()),
        "_links": {"self": server.url("/release")},
        "assets": {"links": [
            {"name": asset, "direct_asset_url": server.url("/asset")},
            {"name": format!("{asset}.b3"), "direct_asset_url": server.url("/asset.b3")},
            {"name": format!("{asset}.minisig"), "direct_asset_url": server.url("/asset.minisig")},
        ]},
    })
    .to_string()
}

pub(super) fn b3_line(bytes: &[u8]) -> String {
    format!("{}  {}\n", blake3::hash(bytes).to_hex(), asset())
}

/// The `.minisig` that `secret` makes for `bytes` published as the next version's asset.
pub(super) fn sig_text(secret: &str, bytes: &[u8]) -> String {
    let version = semver::Version::parse(&next_version()).expect("the next version is semver");
    let hashes = signature::hashes::hashes_of(bytes);
    signature::sign_release(secret, &version, &asset(), &hashes).expect("the fixture key signs")
}

/// A server offering the next version, whose binary is `binary`.
pub(super) fn release_server(binary: Vec<u8>) -> FixtureServer {
    let server = FixtureServer::start(vec![]);
    server.route("/github", Reply::ok(github_release(&server)));
    server.route("/gitlab", Reply::ok(gitlab_release(&server)));
    server.route("/asset.b3", Reply::ok(b3_line(&binary)));
    server.route(
        "/asset.minisig",
        Reply::ok(sig_text(RELEASE_SECRET, &binary)),
    );
    server.route("/asset", Reply::ok(binary));
    server
}

/// Starts Orin on the fixture project, as a release build that asks `server` for updates. Only
/// the debug build the suite builds takes the fixture's sources, key and folders: a real release
/// would ask the real forges and write to the real cache, so another binary is refused.
pub(super) fn release_options(server: &FixtureServer) -> Result<LaunchOptions> {
    ensure!(
        std::env::var_os(TEST_BINARY_ENV).is_none(),
        "the update tests run only against the suite's own debug build: unset {TEST_BINARY_ENV}"
    );
    Ok(LaunchOptions {
        open_project: true,
        env: vec![
            ("ORIN_RELEASE_TARGET".into(), TARGET.into()),
            (
                "ORIN_UPDATE_KEY".into(),
                signature::public_key(RELEASE_SECRET).expect("the fixture key has a public half"),
            ),
            (
                "ORIN_UPDATE_SOURCES".into(),
                format!("{}|{}", server.url("/github"), server.url("/gitlab")),
            ),
        ],
        ..LaunchOptions::default()
    })
}
