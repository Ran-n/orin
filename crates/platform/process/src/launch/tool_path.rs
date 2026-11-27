// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 12:25:47.175648
//+ Revised: 	2026/11/25 19:51:01.655351
// -----------------------------------------------------------------------------

//! The folders searched for agent CLIs and their tools.

use std::{
    env,
    ffi::OsString,
    path::{Path, PathBuf},
};

/// Where user-level tools are installed, under the home folder.
#[cfg(windows)]
const HOME_FOLDERS: &[&str] = &[
    ".local/bin",
    ".npm-global/bin",
    "AppData/Roaming/npm",
    "scoop/shims",
];
#[cfg(unix)]
const HOME_FOLDERS: &[&str] = &[".local/bin", ".npm-global/bin"];
/// Environment variables that point at Node installations, with the folder under each.
#[cfg(windows)]
const VARIABLE_FOLDERS: [(&str, &str); 5] = [
    ("NVM_SYMLINK", ""),
    ("NVM_HOME", ""),
    ("ProgramFiles", "nodejs"),
    ("LOCALAPPDATA", "Programs/nodejs"),
    ("APPDATA", "npm"),
];
#[cfg(unix)]
const SYSTEM_FOLDERS: [&str; 2] = ["/usr/local/bin", "/opt/homebrew/bin"];

/// Whether the search also looks in the standard places tools are installed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Discovery {
    /// Configured folders, `PATH`, then the standard user and system installations.
    Installations,
    /// Configured folders and `PATH` only, as the test driver runs.
    Skipped,
}

/// Search configured tool folders first, then PATH and standard user installations.
pub fn tool_path(extra: &[PathBuf], discovery: Discovery) -> Option<OsString> {
    let unique = unique_absolute(search_order(extra, discovery));
    match env::join_paths(unique) {
        Ok(path) => Some(path),
        Err(error) => {
            tracing::error!(%error, "Tool search path could not be constructed");
            None
        }
    }
}

/// Configured folders, then `PATH`, then the discovered installations when asked for.
fn search_order(extra: &[PathBuf], discovery: Discovery) -> Vec<PathBuf> {
    let mut directories = extra.to_vec();
    directories.extend(
        env::var_os("PATH")
            .iter()
            .flat_map(|path| env::split_paths(path)),
    );
    if discovery == Discovery::Installations {
        directories.extend(discovered());
    }
    directories
}

/// Each absolute folder once, in its first position. A folder no search path can name (it holds
/// the list's separator) is left out, so it doesn't cost every other one.
fn unique_absolute(directories: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut unique = Vec::new();
    for directory in directories {
        if directory.is_absolute() && !unique.contains(&directory) && is_listable(&directory) {
            unique.push(directory);
        }
    }
    unique
}

/// Whether a search path can name `directory`. One that can't is logged.
fn is_listable(directory: &Path) -> bool {
    let joined = env::join_paths([directory]);
    if let Err(error) = &joined {
        tracing::warn!(%error, "A tool folder was left out of the search path");
    }
    joined.is_ok()
}

/// The standard places tools are installed that `PATH` may not name.
fn discovered() -> Vec<PathBuf> {
    let mut directories = Vec::new();
    #[cfg(windows)]
    directories.extend(super::registry::tool_directories());
    if let Some(base) = directories::BaseDirs::new() {
        let home = base.home_dir();
        directories.extend(HOME_FOLDERS.iter().map(|folder| home.join(folder)));
    }
    #[cfg(windows)]
    for (variable, suffix) in VARIABLE_FOLDERS {
        if let Some(root) = env::var_os(variable) {
            directories.push(PathBuf::from(root).join(suffix));
        }
    }
    #[cfg(unix)]
    directories.extend(SYSTEM_FOLDERS.iter().map(PathBuf::from));
    directories
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::launch::{expand::expand_environment, resolve};

    #[test]
    fn platform_tool_discovery_retains_only_absolute_folders() {
        let path = tool_path(&[], Discovery::Installations).unwrap();
        assert!(env::split_paths(&path).all(|folder| folder.is_absolute()));
        #[cfg(windows)]
        assert!(
            !super::super::registry::tool_directories().is_empty(),
            "Windows' registered tool paths must be discoverable without Explorer's PATH"
        );
    }

    #[test]
    fn regression_one_folder_that_cannot_be_listed_does_not_hide_the_others() {
        // A folder named with the list's own separator used to leave every agent without a search
        // path, each saying it wasn't installed.
        let unlistable = if cfg!(windows) { r#"C:\a"b"# } else { "/a:b" };
        let folder = tempfile::tempdir().unwrap();
        let folders = [PathBuf::from(unlistable), folder.path().to_owned()];
        let path = tool_path(&folders, Discovery::Skipped).unwrap();
        assert!(env::split_paths(&path).any(|entry| entry == folder.path()));
    }

    #[test]
    fn nested_environment_paths_expand_and_unknown_variables_remain_literal() {
        let lookup = |name: &str| match name {
            "NODE" => Some("%ROOT%/node".into()),
            "ROOT" => Some("C:/Tools Ω".into()),
            "LOOP" => Some("%LOOP%/again".into()),
            _ => None,
        };
        assert_eq!(
            expand_environment("%NODE%/bin", lookup),
            "C:/Tools Ω/node/bin"
        );
        assert_eq!(expand_environment("%MISSING%/bin", lookup), "%MISSING%/bin");
        assert_eq!(expand_environment("folder%tail", lookup), "folder%tail");
        assert_eq!(
            expand_environment("%LOOP%", lookup),
            "%LOOP%/again/again/again/again"
        );
    }

    #[test]
    fn configured_tool_folders_take_priority_and_survive_spaces_and_unicode() {
        let folder = tempfile::Builder::new()
            .prefix("orin tools Ω ")
            .tempdir()
            .unwrap();
        let executable = folder.path().join(if cfg!(windows) {
            "orin-tool-probe.exe"
        } else {
            "orin-tool-probe"
        });
        std::fs::write(&executable, "fixture").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&executable, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let folders = [folder.path().to_owned(), folder.path().to_owned()];
        let path = tool_path(&folders, Discovery::Skipped).unwrap();
        assert_eq!(
            resolve(Path::new("orin-tool-probe"), Some(&path)),
            Some(executable)
        );
        assert_eq!(
            env::split_paths(&path)
                .filter(|entry| entry == folder.path())
                .count(),
            1
        );
    }
}
