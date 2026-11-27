// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/12 22:43:37.403166
//+ Revised: 	2026/11/24 07:48:24.012370
// -----------------------------------------------------------------------------

//! Which release build this binary is, and what its file is called in a release.
//!
//! Release builds are compiled with `ORIN_RELEASE_TARGET=<target key>`. Any other build (a
//! developer's `cargo run`, a binary someone built themselves) has no target and never updates
//! itself, so the updater can't overwrite `target/debug/orin` or a hand-made build.

use std::sync::Once;

/// Every target a release carries a binary for, as `<os>-<arch>`.
pub const TARGETS: [&str; 3] = ["windows-x86_64", "linux-x86_64", "macos-aarch64"];

/// The target this binary was released for, or `None` for a build from source.
///
/// Debug builds also read the variable at run time, so rendered tests can exercise the updater
/// without a release build; a release build only trusts what it was compiled with.
pub fn release_target() -> Option<&'static str> {
    static RUNTIME: std::sync::OnceLock<Option<&'static str>> = std::sync::OnceLock::new();
    known_target(option_env!("ORIN_RELEASE_TARGET")).or_else(|| {
        *RUNTIME.get_or_init(|| {
            if !cfg!(debug_assertions) {
                return None;
            }
            let value = std::env::var("ORIN_RELEASE_TARGET").ok()?;
            TARGETS.iter().copied().find(|target| *target == value)
        })
    })
}

fn known_target(value: Option<&'static str>) -> Option<&'static str> {
    let value = value.filter(|value| !value.is_empty())?;
    if TARGETS.contains(&value) {
        return Some(value);
    }
    static WARNED: Once = Once::new();
    WARNED.call_once(|| {
        tracing::warn!(
            target: "orin::update",
            value,
            "Unknown ORIN_RELEASE_TARGET; treating this as a build from source"
        );
    });
    None
}

/// The release asset holding `version` for `target`: `orin-<version>-<target>-portable`, plus
/// `.exe` on Windows, so it is told apart from the `-setup` installer. The single definition of
/// the naming, shared by CI (through `orin-asset-name`) and the updater, so the two can't drift
/// apart.
pub fn asset_name(version: &semver::Version, target: &str) -> String {
    format!("orin-{version}-{target}-portable{}", extension(target))
}

/// The name copies from before the `-portable` names (0.3.0 and earlier) look for:
/// `orin-<version>-<target>`, plus `.exe` on Windows.
/// Every release also carries its portable build under this name, so those copies still find
/// their update; it stays for months, until the owner agrees to drop it.
pub fn legacy_asset_name(version: &semver::Version, target: &str) -> String {
    format!("orin-{version}-{target}{}", extension(target))
}

/// The installer holding `version` for `target`: `orin-<version>-<target>-setup` and the extension
/// of its system's installer. The packaging scripts are checked against it.
pub fn installer_name(version: &semver::Version, target: &str) -> String {
    let extension = match target.split_once('-') {
        Some(("windows", _)) => "exe",
        Some(("macos", _)) => "dmg",
        _ => "sh",
    };
    format!("orin-{version}-{target}-setup.{extension}")
}

/// Every asset a release of `version` carries, without its checksums and signatures: what is
/// signed.
pub fn release_assets(version: &semver::Version) -> Vec<String> {
    TARGETS
        .iter()
        .flat_map(|target| {
            [
                asset_name(version, target),
                legacy_asset_name(version, target),
                installer_name(version, target),
            ]
        })
        .collect()
}

fn extension(target: &str) -> &'static str {
    if target.starts_with("windows-") {
        ".exe"
    } else {
        ""
    }
}

/// The checksum file published next to `asset`.
pub fn checksum_name(asset: &str) -> String {
    format!("{asset}.b3")
}

/// The signature file published next to `asset`, made with `orin-sign` in minisign's format.
pub fn signature_name(asset: &str) -> String {
    format!("{asset}.minisig")
}

/// The signature file Orin 0.3.0 looks for next to `asset`, in its own older format. Published
/// only so those copies can still update (see `signature::bridge`).
pub fn bridge_signature_name(asset: &str) -> String {
    format!("{asset}.sig")
}

/// The running version, from `Cargo.toml`.
pub fn current_version() -> semver::Version {
    semver::Version::parse(env!("CARGO_PKG_VERSION")).expect("Cargo.toml holds a semver version")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_asset_name_per_target() {
        let version = semver::Version::new(0, 2, 0);
        let names: Vec<String> = TARGETS
            .iter()
            .map(|target| asset_name(&version, target))
            .collect();
        assert_eq!(
            names,
            [
                "orin-0.2.0-windows-x86_64-portable.exe",
                "orin-0.2.0-linux-x86_64-portable",
                "orin-0.2.0-macos-aarch64-portable"
            ]
        );
        assert_eq!(
            checksum_name(&names[1]),
            "orin-0.2.0-linux-x86_64-portable.b3"
        );
        assert_eq!(
            signature_name(&names[1]),
            "orin-0.2.0-linux-x86_64-portable.minisig"
        );
        assert_eq!(
            bridge_signature_name(&names[1]),
            "orin-0.2.0-linux-x86_64-portable.sig"
        );
    }

    #[test]
    fn unit_legacy_asset_name_is_what_older_copies_look_for() {
        let version = semver::Version::new(0, 2, 0);
        let names: Vec<String> = TARGETS
            .iter()
            .map(|target| legacy_asset_name(&version, target))
            .collect();
        assert_eq!(
            names,
            [
                "orin-0.2.0-windows-x86_64.exe",
                "orin-0.2.0-linux-x86_64",
                "orin-0.2.0-macos-aarch64"
            ]
        );
    }

    #[test]
    fn unit_a_release_carries_nine_assets_with_distinct_names() {
        let mut assets = release_assets(&semver::Version::new(0, 2, 0));
        for installer in [
            "orin-0.2.0-windows-x86_64-setup.exe",
            "orin-0.2.0-linux-x86_64-setup.sh",
            "orin-0.2.0-macos-aarch64-setup.dmg",
        ] {
            assert!(assets.iter().any(|asset| asset == installer), "{installer}");
        }
        assets.sort();
        assets.dedup();
        assert_eq!(assets.len(), 9);
    }

    #[test]
    fn unit_asset_name_keeps_prerelease() {
        let version = semver::Version::parse("0.2.0-rc.1").unwrap();
        assert_eq!(
            asset_name(&version, "linux-x86_64"),
            "orin-0.2.0-rc.1-linux-x86_64-portable"
        );
    }

    #[test]
    fn unit_source_builds_have_no_target() {
        // A normal `cargo test` run is a build from source.
        if option_env!("ORIN_RELEASE_TARGET").is_none()
            && std::env::var_os("ORIN_RELEASE_TARGET").is_none()
        {
            assert_eq!(release_target(), None);
        }
        assert_eq!(known_target(None), None);
        assert_eq!(known_target(Some("")), None);
        assert_eq!(known_target(Some("plan9-mips")), None);
        assert_eq!(known_target(Some("linux-x86_64")), Some("linux-x86_64"));
    }

    #[test]
    fn unit_current_version_is_the_package_version() {
        assert_eq!(current_version().to_string(), env!("CARGO_PKG_VERSION"));
    }
}
