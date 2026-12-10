/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 07:32:38.865152
+ Revised: 	2026/12/10 07:32:38.865152
*/

//! Signing a file that isn't one of Orin's own, such as the account service's binary: only a
//! `.minisig`, with a trusted comment Orin's updater never accepts.

use crate::{assets::write_all_beside, reason};
use orin_update::{
    signature::{
        hashes::{FileHasher, Hashes},
        minisign,
    },
    target::{current_version, release_assets},
};
use std::{fs, path::Path};

#[cfg(test)]
mod tests;

/// What starts the trusted comment of a file that isn't one of Orin's own: Orin's updater only
/// accepts `orin-release-v2`, so no signature made here can pass for a build of Orin.
const KIND: &str = "orin-file-v1";
/// Files that already say something about another file, never signed themselves.
const ABOUT_ANOTHER: [&str; 3] = [".b3", ".minisig", ".sig"];

/// The trusted comment of `name`, whose BLAKE3 hash is `checksum`.
pub fn comment(name: &str, checksum: &str) -> String {
    format!(
        "{KIND} file:{name} blake3:{}",
        checksum.to_ascii_lowercase()
    )
}

/// The name of `file`, refused when it is one of Orin's own assets (those are signed with
/// `sign`, which writes both formats Orin's updaters read) or a checksum or signature.
fn other_name(file: &Path) -> Result<&str, String> {
    let name = file
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| format!("{} has no usable file name", file.display()))?;
    if release_assets(&current_version())
        .iter()
        .any(|asset| asset == name)
    {
        return Err(format!(
            "{name} is an asset of Orin itself: sign it with `orin-sign sign`"
        ));
    }
    if ABOUT_ANOTHER.iter().any(|suffix| name.ends_with(suffix)) {
        return Err(format!(
            "{name} is a checksum or a signature, not a file to sign"
        ));
    }
    Ok(name)
}

fn hashes(file: &Path) -> Result<Hashes, String> {
    let unreadable = |error| format!("{} couldn't be read: {error}", file.display());
    let mut hasher = FileHasher::default();
    let mut reader = fs::File::open(file).map_err(unreadable)?;
    std::io::copy(&mut reader, &mut hasher).map_err(unreadable)?;
    Ok(hasher.finish())
}

/// Write `<file>.minisig` beside a file that isn't one of Orin's own, such as the account
/// service's binary, in minisign's format: `minisign -Vm <file> -p <key>` checks it.
pub fn sign_other(secret: &str, file: &Path) -> Result<(), String> {
    let name = other_name(file)?;
    let hashes = hashes(file)?;
    let signature = minisign::sign(secret, &comment(name, &hashes.checksum), &hashes.prehash)
        .map_err(|error| format!("{}; nothing was signed", reason(error)))?;
    for path in write_all_beside(file, [(format!("{name}.minisig"), signature)])? {
        println!("{}", path.display());
    }
    Ok(())
}
