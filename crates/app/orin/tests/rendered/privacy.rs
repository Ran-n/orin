/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/15 18:15:54.738920
+ Revised: 	2026/12/27 07:12:35.767344
*/

//! Keeping the developer's own data out of what the rendered tests show and capture.
//!
//! A screenshot is committed as a baseline and used in the README, and no text scanner reads
//! pixels. So nothing personal may reach the screen in the first place: the app under test runs
//! in a scratch folder outside the user's profile, and every state the driver reports is checked
//! for the user's name before a test can capture it.

use std::{
    io::ErrorKind,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result, ensure};
use serde_json::Value;
use tempfile::TempDir;

/// The folder scratch folders are made in, shown wherever the app shows a path.
const SCRATCH_ROOT: &str = "orin-tests";

/// A new scratch folder outside the user's profile, deleted when dropped.
///
/// The system temporary folder is inside the profile on Windows
/// (`C:\Users\<name>\AppData\Local\Temp`), so its path names the user. The shared `Public`
/// profile is writable by every user and names nobody.
pub fn scratch() -> Result<TempDir> {
    let root = neutral_root()?.join(SCRATCH_ROOT);
    std::fs::create_dir_all(&root)
        .with_context(|| format!("{} couldn't be created", root.display()))?;
    let scratch = numbered_folder(&root)?;
    let shown = scratch.path().to_string_lossy();
    ensure!(
        exposed(&shown, &personal_terms()).is_none(),
        "the scratch folder {shown} would show personal data in captures"
    );
    Ok(scratch)
}

/// A new folder with a name of its own in `root`. The name has digits only, which are about equally
/// wide in every font: a menu is as wide as the path it shows, so letters would move its edge from
/// one run to the next.
fn numbered_folder(root: &Path) -> Result<TempDir> {
    const NAMES: u32 = 1_000_000;
    loop {
        let now = SystemTime::now().duration_since(UNIX_EPOCH)?;
        let number = now.subsec_nanos() / 100 % NAMES;
        let made = tempfile::Builder::new()
            .prefix(&format!(".tmp{number:06}"))
            .rand_bytes(0)
            .tempdir_in(root);
        match made {
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
            made => return made.context("a scratch folder"),
        }
    }
}

/// The system's temporary folder: outside every home folder, and it names nobody. macOS's own
/// `TMPDIR` is a folder of the user's, so it isn't asked for.
#[cfg(unix)]
fn neutral_root() -> Result<PathBuf> {
    // Its real path: macOS's `/tmp` is a link, and the app shows where links lead.
    std::fs::canonicalize("/tmp").context("/tmp must exist")
}

#[cfg(windows)]
fn neutral_root() -> Result<PathBuf> {
    std::env::var_os("PUBLIC")
        .map(PathBuf::from)
        .filter(|public| public.is_dir())
        .context("PUBLIC must name the shared profile folder on Windows")
}

/// What would identify whoever runs the tests: their account name and their profile folder's.
pub fn personal_terms() -> Vec<String> {
    let (user, profile) = if cfg!(windows) {
        ("USERNAME", "USERPROFILE")
    } else {
        ("USER", "HOME")
    };
    let profile = std::env::var_os(profile).map(PathBuf::from);
    let folder = profile
        .as_deref()
        .and_then(Path::file_name)
        .map(|name| name.to_string_lossy().into_owned());
    let mut terms: Vec<String> = [std::env::var(user).ok(), folder]
        .into_iter()
        .flatten()
        .map(|term| term.to_lowercase())
        .filter(|term| !term.is_empty())
        .collect();
    terms.sort();
    terms.dedup();
    terms
}

/// The term `text` gives away, if any: one of `terms` as a whole folder of a path, whatever its
/// case and whatever follows it. A term inside a longer name ("me" in "name") is not a match.
pub fn exposed<'a>(text: &str, terms: &'a [String]) -> Option<&'a str> {
    let text = text.to_lowercase();
    terms
        .iter()
        .find(|term| {
            text.match_indices(term.as_str())
                .any(|(at, found)| names_folder(&text[..at], &text[at + found.len()..]))
        })
        .map(String::as_str)
}

/// Whether a name with `before` and `after` around it is a folder of a path. One that starts the
/// text must fill it, or start a path or an `account@computer` prompt: it may be an ordinary word.
fn names_folder(before: &str, after: &str) -> bool {
    if before.is_empty() {
        return after.is_empty() || after.starts_with(['\\', '/', '@']);
    }
    before.ends_with(['\\', '/']) && !goes_on(after)
}

/// Whether `after` makes the name before it a longer one: a letter, a digit or a dash, or a dot
/// with more of the name behind it ("maria.rs").
fn goes_on(after: &str) -> bool {
    let of_a_name = |character: char| character.is_alphanumeric() || "_-".contains(character);
    let rest = after.strip_prefix('.').unwrap_or(after);
    rest.starts_with(of_a_name)
}

/// Fail when any text in `state` (a key or a value, at any depth) names the user.
pub fn assert_nothing_personal(state: &Value) -> Result<()> {
    assert_nothing_in(state, &personal_terms())
}

fn assert_nothing_in(state: &Value, terms: &[String]) -> Result<()> {
    let mut texts = Vec::new();
    collect_texts(state, &mut texts);
    for text in texts {
        ensure!(
            exposed(text, terms).is_none(),
            "the app under test shows personal data ({text:?}); run it from privacy::scratch()"
        );
    }
    Ok(())
}

fn collect_texts<'a>(value: &'a Value, texts: &mut Vec<&'a str>) {
    match value {
        Value::String(text) => texts.push(text),
        Value::Array(items) => items.iter().for_each(|item| collect_texts(item, texts)),
        Value::Object(fields) => {
            for (key, field) in fields {
                texts.push(key);
                collect_texts(field, texts);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn terms() -> Vec<String> {
        vec!["maria".to_owned()]
    }

    #[test]
    fn unit_scratch_folders_have_names_of_their_own_as_wide_as_each_other() {
        let root = tempfile::tempdir().unwrap();
        let folders: Vec<_> = (0..20)
            .map(|_| numbered_folder(root.path()).unwrap())
            .collect();
        assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 20);
        for folder in &folders {
            let name = folder.path().file_name().unwrap().to_str().unwrap();
            let digits = name.strip_prefix(".tmp").unwrap();
            assert!(
                digits.len() == 6 && digits.bytes().all(|byte| byte.is_ascii_digit()),
                "{name}"
            );
        }
    }

    #[test]
    fn unit_a_profile_path_is_exposed_whatever_its_case_or_separator() {
        for text in [
            r"C:\Users\maria\AppData\Local\Temp\.tmpAbc",
            r"c:\users\MARIA\project",
            "/home/maria/project",
            r"D:\work\maria",
        ] {
            assert_eq!(exposed(text, &terms()), Some("maria"), "{text}");
        }
    }

    #[test]
    fn unit_a_name_inside_another_word_is_not_exposed() {
        for text in [
            r"C:\Users\Public\orin-tests\.tmpAbc",
            r"C:\Users\mariana\project",
            "Marias notes",
            "",
        ] {
            assert_eq!(exposed(text, &terms()), None, "{text}");
        }
        assert_eq!(exposed(r"C:\Users\maria", &[]), None, "no terms, no match");
    }

    #[test]
    fn regression_a_profile_path_is_exposed_whatever_follows_it() {
        // Only a whole path component was matched, so terminal output passed.
        for text in [
            r"C:\Users\maria>dir",
            r#""C:\Users\maria""#,
            "C:\\Users\\maria\nfoo",
            "maria@host:~$",
            "at /home/mariana or /home/maria.",
        ] {
            assert_eq!(exposed(text, &terms()), Some("maria"), "{text}");
        }
    }

    #[test]
    fn unit_a_longer_name_or_a_word_in_a_sentence_is_not_exposed() {
        for text in [
            r"C:\Users\maria-jose",
            r"C:\Users\maria_2",
            "/home/mariá",
            "src/maria.rs",
            "Maria is a name",
            "call maria>now",
        ] {
            assert_eq!(exposed(text, &terms()), None, "{text}");
        }
    }

    #[test]
    fn unit_personal_data_is_found_at_any_depth_of_the_state() {
        let clean =
            json!({"page": "welcome", "recent_projects": [r"C:\Users\Public\orin-tests\a"]});
        assert_nothing_in(&clean, &terms()).unwrap_or_else(|error| panic!("{error:#}"));
        for state in [
            json!({"recent_projects": [r"C:\Users\Public\x", r"C:\Users\maria\gone"]}),
            json!({"update": {"error": {"path": "/home/maria/orin"}}}),
            json!({r"C:\Users\maria\key": 1}),
        ] {
            let error = assert_nothing_in(&state, &terms()).unwrap_err().to_string();
            assert!(error.contains("personal data"), "{error}");
        }
    }

    #[test]
    fn unit_the_scratch_folder_is_outside_the_profile_and_cleaned_up() {
        let scratch = scratch().unwrap();
        let path = scratch.path().to_path_buf();
        assert!(path.is_dir());
        assert!(path.to_string_lossy().contains(SCRATCH_ROOT));
        assert_eq!(exposed(&path.to_string_lossy(), &personal_terms()), None);
        if let Some(profile) = std::env::var_os("USERPROFILE") {
            assert!(!path.starts_with(profile), "{}", path.display());
        }
        drop(scratch);
        assert!(!path.exists(), "the scratch folder is deleted when dropped");
    }

    #[test]
    fn unit_the_person_running_the_tests_is_a_known_term() {
        if let Ok(user) = std::env::var("USERNAME") {
            assert!(personal_terms().contains(&user.to_lowercase()));
        }
    }
}
