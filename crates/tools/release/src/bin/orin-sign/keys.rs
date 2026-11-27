// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:38.585433
//+ Revised: 	2026/11/24 07:48:30.630145
// -----------------------------------------------------------------------------

//! The release keys: making one, showing its public half, and reading the secret half. Signing with
//! one is `assets`' work.

use crate::reason;
use orin_update::signature::{RELEASE_KEYS, generate, minisign, public_key};
use std::{
    fs,
    io::{IsTerminal, Read, Write},
    path::Path,
};

/// The `<secret-file>` that means the key is pasted or piped in instead of read from a file.
const NOT_A_FILE: &str = "-";

/// Write a new secret key to `path`, never over an existing file: losing the key that shipped
/// builds trust would leave them unable to update.
pub fn keygen(path: &Path) -> Result<(), String> {
    let secret = generate().map_err(|error| error.to_string())?;
    write_new(path, |file| {
        writeln!(file, "{secret}")?;
        file.sync_all()
    })?;
    public(&secret)
}

/// Create `path`, readable only by its owner, and have `write` fill it. A file that couldn't be
/// filled is removed: half a key is no key, and it would refuse the next `keygen`.
fn write_new(
    path: &Path,
    write: impl FnOnce(&mut fs::File) -> std::io::Result<()>,
) -> Result<(), String> {
    let mut file = owner_only()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| format!("{} couldn't be created: {error}", path.display()))?;
    write(&mut file).map_err(|error| {
        drop(file);
        let left = match fs::remove_file(path) {
            Ok(()) => String::new(),
            Err(error) => format!(", and the unfinished file couldn't be removed: {error}"),
        };
        format!("{} couldn't be written: {error}{left}", path.display())
    })
}

/// Options that create a file only its owner can read.
#[cfg(unix)]
fn owner_only() -> fs::OpenOptions {
    let mut options = fs::OpenOptions::new();
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options
}

/// On Windows the folder's permissions decide who can read a file in it.
#[cfg(not(unix))]
fn owner_only() -> fs::OpenOptions {
    fs::OpenOptions::new()
}

/// Print the public half of `secret`: the hex that goes in `RELEASE_KEYS`, then the same key
/// as `minisign -P` takes it.
pub fn public(secret: &str) -> Result<(), String> {
    let key = public_key(secret).map_err(reason)?;
    println!("{key}");
    println!("{}", minisign::public_key(&key).map_err(reason)?);
    Ok(())
}

/// Print the keys Orin is built with in minisign's form: the signing key, then the backup.
pub fn keys() -> Result<(), String> {
    for key in RELEASE_KEYS {
        println!("{}", minisign::public_key(key).map_err(reason)?);
    }
    Ok(())
}

/// The secret key in `path`. When `path` is `-`: pasted at a prompt that doesn't show it, or
/// read from standard input when that isn't a terminal.
pub fn read_secret(path: &Path) -> Result<String, String> {
    let secret = if path == Path::new(NOT_A_FILE) {
        read_unseen()
    } else {
        fs::read_to_string(path)
            .map_err(|error| format!("{} couldn't be read: {error}", path.display()))
    }?;
    Ok(secret.trim().to_owned())
}

/// The key pasted at a prompt that doesn't show it, or piped in when standard input isn't a terminal.
fn read_unseen() -> Result<String, String> {
    if std::io::stdin().is_terminal() {
        prompt_hidden(|message| rpassword::prompt_password(message))
    } else {
        read_piped(std::io::stdin().lock())
    }
}

/// Ask for the key with `prompt`, which must not show what is typed.
fn prompt_hidden(prompt: impl FnOnce(&str) -> std::io::Result<String>) -> Result<String, String> {
    prompt("Paste the release key (it isn't shown), then press Enter: ")
        .map_err(|error| format!("the key couldn't be read from the terminal: {error}"))
}

/// The key read from `input` to its end.
fn read_piped(mut input: impl Read) -> Result<String, String> {
    let mut piped = String::new();
    input
        .read_to_string(&mut piped)
        .map(|_| piped)
        .map_err(|error| format!("the key couldn't be read from standard input: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    /// A standard input that fails at once, as a closed or broken pipe does.
    struct BrokenInput;

    impl Read for BrokenInput {
        fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("the pipe broke"))
        }
    }

    #[test]
    fn regression_a_key_that_cannot_be_written_leaves_no_file_behind() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("release.key");
        let refusal = write_new(&path, |file| {
            file.write_all(b"half a k")?;
            Err(io::Error::other("the disk is full"))
        })
        .unwrap_err();
        assert!(refusal.contains("the disk is full"), "{refusal}");
        assert!(!path.exists(), "the next keygen isn't refused");
        assert_eq!(write_new(&path, |file| file.write_all(b"key")), Ok(()));
    }

    #[cfg(unix)]
    #[test]
    fn regression_a_new_key_is_readable_only_by_its_owner() {
        use std::os::unix::fs::PermissionsExt;
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("release.key");
        keygen(&path).unwrap();
        let mode = fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    #[test]
    fn unit_a_key_file_is_read_without_its_surrounding_whitespace() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("release.key");
        fs::write(&path, "  5a5a \n").unwrap();
        assert_eq!(read_secret(&path), Ok("5a5a".to_owned()));
    }

    #[test]
    fn unit_a_missing_key_file_names_the_file_it_could_not_read() {
        let path = Path::new("no-such-folder/release.key");
        let refusal = read_secret(path).unwrap_err();
        assert!(refusal.starts_with("no-such-folder"), "{refusal}");
        assert!(refusal.contains("couldn't be read"), "{refusal}");
    }

    #[test]
    fn unit_piped_input_is_read_to_its_end() {
        assert_eq!(read_piped(&b"abc\ndef"[..]), Ok("abc\ndef".to_owned()));
    }

    #[test]
    fn unit_piped_input_that_breaks_is_refused_with_the_reason() {
        let refusal = read_piped(BrokenInput).unwrap_err();
        assert!(refusal.contains("standard input"), "{refusal}");
        assert!(refusal.contains("the pipe broke"), "{refusal}");
    }

    #[test]
    fn unit_a_prompt_that_fails_is_refused_with_the_reason() {
        let refusal = prompt_hidden(|_| Err(io::Error::other("no console"))).unwrap_err();
        assert!(refusal.contains("from the terminal"), "{refusal}");
        assert!(refusal.contains("no console"), "{refusal}");
    }

    #[test]
    fn unit_the_prompt_is_asked_once_and_its_answer_returned() {
        let mut asked = Vec::new();
        let answer = prompt_hidden(|message| {
            asked.push(message.to_owned());
            Ok("secret".to_owned())
        });
        assert_eq!(answer, Ok("secret".to_owned()));
        assert_eq!(asked.len(), 1);
        assert!(asked[0].contains("isn't shown"), "{}", asked[0]);
    }
}
