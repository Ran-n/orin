/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/14 12:09:01.976775
+ Revised: 	2026/12/10 07:32:39.002194
*/

//! Sign release assets, so Orin's updater can tell the maintainer's files from anyone else's.
//!
//! - `orin-sign keygen <secret-file>` makes a new secret key and prints its public key.
//! - `orin-sign public <secret-file>` prints the public key of an existing secret key: in hex,
//!   as Orin is built with it, and in the form `minisign -P` takes.
//! - `orin-sign sign <secret-file> <asset>...` writes `<asset>.minisig` next to each asset, in
//!   minisign's format, and `<asset>.sig` in the older format Orin 0.3.0 reads.
//! - `orin-sign verify <asset>...` checks both files of each asset against the keys Orin is
//!   built with.
//! - `orin-sign keys` prints the keys Orin is built with, as `minisign -P` takes them.
//! - `orin-sign sign-other <secret-file> <file>...` writes `<file>.minisig` next to each file
//!   that isn't one of Orin's own assets, such as the account service's binaries, in minisign's
//!   format with a trusted comment Orin's updater never accepts.
//!
//! `<secret-file>` may be `-` for `public` and `sign`, so the key never rests in a file: in a
//! terminal it is asked for and pasted without being shown (copy it from a password manager);
//! otherwise it is read from standard input, for a password manager's command line to pipe in.
//! An asset is signed as this checkout's version, so run it from the tag being released.

mod assets;
mod keys;
mod others;

use orin_update::{
    release::UpdateError,
    signature::{RELEASE_KEYS, SECRET_KEY},
};
use std::{path::Path, process::ExitCode};

const USAGE: &str = "Usage:
  orin-sign keygen <secret-file>
  orin-sign public <secret-file>
  orin-sign sign <secret-file> <asset>...
  orin-sign verify <asset>...
  orin-sign keys
  orin-sign sign-other <secret-file> <file>...
<secret-file> may be - to paste the key unseen, or to pipe it in.";

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match run(&arguments) {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!("{reason}");
            ExitCode::FAILURE
        }
    }
}

fn run(arguments: &[&str]) -> Result<(), String> {
    match arguments {
        ["keygen", secret] => keys::keygen(Path::new(secret)),
        ["public", secret] => keys::public(&keys::read_secret(Path::new(secret))?),
        ["sign", secret, assets @ ..] if !assets.is_empty() => {
            let secret = keys::read_secret(Path::new(secret))?;
            each(assets, |asset| assets::sign_asset(&secret, asset))
        }
        ["verify", assets @ ..] if !assets.is_empty() => {
            each(assets, |asset| assets::verify_asset(asset, &RELEASE_KEYS))
        }
        ["keys"] => keys::keys(),
        ["sign-other", secret, files @ ..] if !files.is_empty() => {
            let secret = keys::read_secret(Path::new(secret))?;
            each(files, |file| others::sign_other(&secret, file))
        }
        _ => Err(USAGE.to_owned()),
    }
}

/// Do `action` to every asset, stopping at the first that fails.
fn each(assets: &[&str], action: impl Fn(&Path) -> Result<(), String>) -> Result<(), String> {
    assets.iter().try_for_each(|asset| action(Path::new(asset)))
}

/// Why a key or signature was refused, in the words of someone at a terminal.
fn reason(error: UpdateError) -> String {
    match error {
        UpdateError::Parse(SECRET_KEY) => "the secret key isn't 64 hex digits".into(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_a_malformed_secret_key_is_reported_in_words_for_a_terminal() {
        assert_eq!(
            reason(UpdateError::Parse(SECRET_KEY)),
            "the secret key isn't 64 hex digits"
        );
    }

    #[test]
    fn unit_other_refusals_keep_their_own_message() {
        assert_eq!(
            reason(UpdateError::Checksum),
            "the download didn't match its checksum"
        );
    }

    #[test]
    fn unit_an_unknown_command_prints_the_usage() {
        assert_eq!(run(&["sign"]), Err(USAGE.to_owned()));
        assert_eq!(run(&["verify"]), Err(USAGE.to_owned()));
    }
}
