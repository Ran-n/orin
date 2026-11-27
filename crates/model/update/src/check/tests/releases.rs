// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/18 18:47:33.129937
//+ Revised: 	2026/11/18 18:47:33.129937
// -----------------------------------------------------------------------------

//! Test releases: complete, without checksums, unsigned, and signed only the older way.

use super::*;
use crate::target::bridge_signature_name;

/// Whether a test release publishes each binary's `.b3`.
#[derive(Clone, Copy)]
enum Checksums {
    Published,
    Missing,
}

/// A complete release: each target's binary, its `.b3`, and its `.minisig`.
pub(super) fn release(version: &str, targets: &[&str]) -> Release {
    signed_release(version, targets, Checksums::Published)
}

/// A signed release whose binaries have no `.b3`.
pub(super) fn release_without_checksums(version: &str, targets: &[&str]) -> Release {
    signed_release(version, targets, Checksums::Missing)
}

fn signed_release(version: &str, targets: &[&str], checksums: Checksums) -> Release {
    let mut release = release_assets(version, targets, checksums);
    let names: Vec<String> = targets
        .iter()
        .map(|target| asset_name(&release.version, target))
        .collect();
    release.assets.extend(names.into_iter().map(|name| Asset {
        name: signature_name(&name),
        url: format!("https://example.invalid/{name}.minisig"),
    }));
    release
}

/// A release carrying only the older `.sig` that Orin 0.3.0 reads.
pub(super) fn bridge_signed_release(version: &str, target: &str) -> Release {
    let mut release = unsigned_release(version, &[target]);
    let name = bridge_signature_name(&asset_name(&release.version, target));
    release.assets.push(Asset {
        url: format!("https://example.invalid/{name}"),
        name,
    });
    release
}

/// Each target's binary and `.b3`, with no signature.
pub(super) fn unsigned_release(version: &str, targets: &[&str]) -> Release {
    release_assets(version, targets, Checksums::Published)
}

fn release_assets(version: &str, targets: &[&str], checksums: Checksums) -> Release {
    let version = Version::parse(version).unwrap();
    let mut assets = Vec::new();
    for target in targets {
        let name = asset_name(&version, target);
        if matches!(checksums, Checksums::Published) {
            assets.push(Asset {
                name: checksum_name(&name),
                url: format!("https://example.invalid/{name}.b3"),
            });
        }
        assets.push(Asset {
            url: format!("https://example.invalid/{name}"),
            name,
        });
    }
    Release {
        version,
        page: "https://example.invalid/release".into(),
        assets,
    }
}
