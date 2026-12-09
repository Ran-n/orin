/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 17:17:22.890552
+ Revised: 	2026/12/02 16:35:25.632309
*/

//! Turning off the content filters a repository's own config names.
//!
//! `git status` and `git diff` pass a changed file through its `filter.<name>.clean` or `.process`
//! command. The name comes from the repository's attributes and the command from config: a command
//! the person set up for every repository (Git LFS) is theirs to run, one from the repository's own
//! config is code that came with the folder. Doesn't own: the other programs Git can run while
//! reading (`git.rs`).

use super::{failure, git_output};
use crate::{Project, ProjectError};
use std::{collections::BTreeSet, ffi::OsString, process::Command};

/// Lists every filter setting, and the Git LFS extensions (commands its filter runs).
const LIST: [&str; 6] = [
    "config",
    "--null",
    "--show-scope",
    "--name-only",
    "--get-regexp",
    r"^(filter|lfs\.extension)\.",
];
/// What `git config` exits with when nothing matched.
const NONE_FOUND: i32 = 1;
/// Where a setting may come from without having come with the folder.
const OWN_SCOPES: [&[u8]; 3] = [b"system", b"global", b"command"];
const FILTER: &[u8] = b"filter.";
/// What each disabled filter is set to, by the environment variable that holds the value. A value
/// is passed as `--config-env=<name>=<variable>`, which Git splits at the last `=`, so a filter
/// named with one can't pass for another; a Git too old for it refuses the command.
const DISABLED: [(&str, &str); 4] = [
    ("clean", EMPTY),
    ("smudge", EMPTY),
    ("process", EMPTY),
    ("required", FALSE),
];
const EMPTY: &str = "ORIN_GIT_EMPTY";
const FALSE: &str = "ORIN_GIT_FALSE";

impl Project {
    /// What Git's config says about filters, as `scope NUL key NUL` records.
    pub(super) fn filter_settings(&self) -> Result<Vec<u8>, ProjectError> {
        let mut command = self.reading()?;
        command.args(LIST);
        let output = git_output(&mut command)?;
        match output.status.code() {
            Some(0) => Ok(output.stdout),
            Some(NONE_FOUND) => Ok(Vec::new()),
            code => {
                tracing::warn!(target: "orin::project", code, "git filters could not be listed");
                Err(ProjectError::Git(failure(&output)))
            }
        }
    }
}

/// Make `command` run none of the filters in `settings` that came with the repository.
pub(super) fn disable(command: &mut Command, settings: &[u8]) -> Result<(), ProjectError> {
    let drivers = untrusted_drivers(settings);
    if drivers.is_empty() {
        return Ok(());
    }
    command.env(EMPTY, "").env(FALSE, "false");
    for driver in drivers {
        tracing::debug!(target: "orin::project", "a filter from the repository's config is off");
        let name = os_string(driver)?;
        for (key, variable) in DISABLED {
            let mut argument = OsString::from("--config-env=filter.");
            argument.push(&name);
            argument.push(format!(".{key}={variable}"));
            command.arg(argument);
        }
    }
    Ok(())
}

/// Whether the repository's own config has a say in any filter.
pub(super) fn names_untrusted(settings: &[u8]) -> bool {
    !untrusted_drivers(settings).is_empty()
}

/// The filters a repository's own config has a say in. One Git LFS extension in it makes that all
/// of them: the person's own LFS filter would run the extension.
fn untrusted_drivers(settings: &[u8]) -> BTreeSet<&[u8]> {
    let fields: Vec<&[u8]> = settings.split(|&byte| byte == 0).collect();
    let records: Vec<(bool, &[u8])> = fields
        .chunks_exact(2)
        .map(|record| (OWN_SCOPES.contains(&record[0]), record[1]))
        .collect();
    let extended = records
        .iter()
        .any(|(own, key)| !own && !key.starts_with(FILTER));
    records
        .iter()
        .filter(|(own, _)| extended || !own)
        .filter_map(|(_, key)| driver_name(key))
        .collect()
}

/// The `name` of `filter.<name>.<setting>`; it may hold dots itself.
fn driver_name(key: &[u8]) -> Option<&[u8]> {
    let rest = key.strip_prefix(FILTER)?;
    let end = rest.iter().rposition(|&byte| byte == b'.')?;
    Some(&rest[..end])
}

#[cfg(unix)]
fn os_string(name: &[u8]) -> Result<OsString, ProjectError> {
    use std::os::unix::ffi::OsStrExt;
    Ok(std::ffi::OsStr::from_bytes(name).to_owned())
}

/// Windows arguments are text: a name that isn't can't be passed, so nothing is read at all.
#[cfg(not(unix))]
fn os_string(name: &[u8]) -> Result<OsString, ProjectError> {
    std::str::from_utf8(name).map(OsString::from).map_err(|_| {
        ProjectError::Git("A filter in the repository's config has an unreadable name.".into())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drivers(settings: &str) -> Vec<&str> {
        untrusted_drivers(settings.as_bytes())
            .into_iter()
            .map(|driver| std::str::from_utf8(driver).unwrap())
            .collect()
    }

    #[test]
    fn unit_only_the_repositorys_own_filters_are_untrusted() {
        let own = "system\0filter.lfs.clean\0global\0filter.mine.process\0";
        assert!(drivers(own).is_empty());
        assert!(drivers("").is_empty());
        let mixed = format!("{own}local\0filter.a.b=c.clean\0worktree\0filter.x \"y\".process\0");
        assert_eq!(drivers(&mixed), ["a.b=c", "x \"y\""]);
        assert_eq!(
            drivers("local\0filter.lfs.clean\0system\0filter.lfs.clean\0"),
            ["lfs"]
        );
        assert_eq!(drivers("unknown\0filter.new.clean\0"), ["new"]);
    }

    #[test]
    fn unit_an_lfs_extension_makes_every_filter_untrusted() {
        let settings = "system\0filter.lfs.clean\0local\0lfs.extension.evil.clean\0";
        assert_eq!(drivers(settings), ["lfs"]);
        let own = "system\0filter.lfs.clean\0global\0lfs.extension.mine.clean\0";
        assert!(drivers(own).is_empty());
    }

    #[cfg(windows)]
    #[test]
    fn unit_a_name_that_cant_be_passed_refuses_the_command() {
        let mut command = Command::new("git");
        let refused = disable(&mut command, b"local\0filter.\xff.clean\0");
        assert!(matches!(refused, Err(ProjectError::Git(_))));
    }
}
