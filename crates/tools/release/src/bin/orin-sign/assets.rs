// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:38.520496
//+ Revised: 	2026/11/27 02:04:48.715901
// -----------------------------------------------------------------------------

//! Signing a release asset, and checking the signatures beside one.

use crate::reason;
use orin_update::{
    release::UpdateError,
    signature::{
        bridge,
        hashes::{FileHasher, Hashes},
        minisign, sign_release,
    },
    target::{bridge_signature_name, current_version, release_assets, signature_name},
};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

#[cfg(test)]
mod tests;

/// What a signature of `asset` covers: its file name, checked to be this version's, and the
/// hashes of its bytes.
struct Signed {
    name: String,
    hashes: Hashes,
}

fn signed(asset: &Path) -> Result<Signed, String> {
    let name = asset
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| format!("{} has no usable file name", asset.display()))?;
    let version = current_version();
    // The exact names, so a `.b3`, a signature or another version that merely starts the same
    // (`0.4.0-rc.1` for `0.4.0`) is never vouched for.
    if !release_assets(&version).iter().any(|asset| asset == name) {
        return Err(format!(
            "{name} isn't an asset of Orin {version}, the version of this checkout"
        ));
    }
    let unreadable = |error| format!("{} couldn't be read: {error}", asset.display());
    let mut hasher = FileHasher::default();
    let mut file = fs::File::open(asset).map_err(unreadable)?;
    std::io::copy(&mut file, &mut hasher).map_err(unreadable)?;
    Ok(Signed {
        name: name.to_owned(),
        hashes: hasher.finish(),
    })
}

impl Signed {
    /// The statement Orin 0.3.0 expects a `.sig` to be over.
    fn bridge_statement(&self) -> String {
        bridge::statement(&current_version(), &self.name, &self.hashes.checksum)
    }
}

/// Why an asset has no signature: the secret key is the only thing signing can refuse, and one bad
/// key signs no asset at all.
fn unsigned(error: UpdateError) -> String {
    format!("{}; nothing was signed", reason(error))
}

/// A file placed beside the asset, and what it replaced, if anything.
struct Placed {
    path: PathBuf,
    before: Option<Vec<u8>>,
}

/// Write each `(name, text)` beside `asset`, all or nothing: every file is first written to a
/// temporary file in the same folder, and only then renamed into place. A rename that fails takes
/// back the ones already placed, and puts back the signatures they replaced. The paths placed come
/// back only once all are, so none is named that a failure then took back.
fn write_all_beside(asset: &Path, files: [(String, String); 2]) -> Result<Vec<PathBuf>, String> {
    let staged = files
        .into_iter()
        .map(|(name, text)| stage(asset, &name, &text))
        .collect::<Result<Vec<_>, _>>()?;
    // What each replaces, read before any is placed: one that can't be read couldn't be put back.
    let kept = staged
        .iter()
        .map(|(_, path)| replaced(path))
        .collect::<Result<Vec<_>, _>>()?;
    let mut placed: Vec<Placed> = Vec::new();
    for ((temporary, path), before) in staged.into_iter().zip(kept) {
        if let Err(error) = temporary.persist(&path) {
            return Err(undo(&placed, &path, &error.error));
        }
        placed.push(Placed { path, before });
    }
    Ok(placed.into_iter().map(|file| file.path).collect())
}

/// What `path` holds now, to put back if signing fails: none when there is no such file.
fn replaced(path: &Path) -> Result<Option<Vec<u8>>, String> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!(
            "{} couldn't be read to keep it if signing fails: {error}; nothing was signed",
            path.display()
        )),
    }
}

/// `text` written to a new temporary file beside `asset`, and the path it is to be renamed to.
fn stage(asset: &Path, name: &str, text: &str) -> Result<(NamedTempFile, PathBuf), String> {
    let path = asset.with_file_name(name);
    let folder = asset.parent().unwrap_or(Path::new("."));
    let mut temporary = NamedTempFile::new_in(folder)
        .map_err(|error| format!("{} couldn't be written: {error}", path.display()))?;
    temporary
        .write_all(text.as_bytes())
        .and_then(|()| temporary.as_file().sync_all())
        .map_err(|error| format!("{} couldn't be written: {error}", path.display()))?;
    Ok((temporary, path))
}

/// The message for a file that couldn't be placed, after taking back the ones that were, each
/// to what it replaced; a file that couldn't be taken back is named too, since it is then left.
fn undo(placed: &[Placed], failed: &Path, error: &std::io::Error) -> String {
    let mut message = format!("{} couldn't be written: {error}", failed.display());
    for Placed { path, before } in placed {
        let taken_back = match before {
            Some(bytes) => fs::write(path, bytes),
            None => fs::remove_file(path),
        };
        if let Err(error) = taken_back {
            message.push_str(&format!(
                "; {} was written and could not be taken back: {error}",
                path.display()
            ));
        }
    }
    message
}

fn read_beside(asset: &Path, name: String) -> Result<String, String> {
    let path = asset.with_file_name(name);
    fs::read_to_string(&path)
        .map_err(|error| format!("{} couldn't be read: {error}", path.display()))
}

/// Write both signature files of `asset`: nothing is written unless both can be made.
pub fn sign_asset(secret: &str, asset: &Path) -> Result<(), String> {
    let signed = signed(asset)?;
    let version = current_version();
    let minisig = sign_release(secret, &version, &signed.name, &signed.hashes).map_err(unsigned)?;
    let bridged = bridge::sign(secret, &signed.bridge_statement()).map_err(unsigned)?;
    let written = write_all_beside(
        asset,
        [
            (signature_name(&signed.name), minisig),
            (bridge_signature_name(&signed.name), bridged),
        ],
    )?;
    for path in written {
        println!("{}", path.display());
    }
    Ok(())
}

/// Check both signature files of `asset` against `keys`, the release keys Orin is built with.
pub fn verify_asset(asset: &Path, keys: &[&str]) -> Result<(), String> {
    let signed = signed(asset)?;
    let refused = |error: UpdateError| format!("{}: {error}", asset.display());
    let comment = minisign::comment(&current_version(), &signed.name, &signed.hashes.checksum);
    let minisig = read_beside(asset, signature_name(&signed.name))?;
    minisign::accept(keys, &comment, &minisig)
        .and_then(|accepted| accepted.verify_file(&signed.hashes.prehash))
        .map_err(refused)?;
    let bridged = read_beside(asset, bridge_signature_name(&signed.name))?;
    bridge::verify_any(keys, &signed.bridge_statement(), &bridged).map_err(refused)?;
    println!(
        "{}: signed with one of Orin's release keys",
        asset.display()
    );
    Ok(())
}
