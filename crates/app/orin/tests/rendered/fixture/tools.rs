/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 11:58:45.930173
+ Revised: 	2026/12/24 15:27:16.250000
*/

//! The programs around the app under test: its shell, stand-in agent tools, and the search path that
//! finds those and nothing of the tester's.

use anyhow::{Context, Result};
use std::{
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

/// Make tool `name` in `folder`: a batch file on Windows, a shell script elsewhere.
pub fn write_tool(folder: &Path, name: &str, batch: &str, shell: &str) -> Result<()> {
    #[cfg(windows)]
    {
        let _ = shell;
        fs::write(folder.join(format!("{name}.cmd")), batch)?;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = batch;
        let tool = folder.join(name);
        fs::write(&tool, format!("#!/bin/sh\n{shell}"))?;
        fs::set_permissions(&tool, fs::Permissions::from_mode(0o755))?;
    }
    Ok(())
}

#[cfg(windows)]
pub(super) fn without_console(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    command.creation_flags(0x0800_0000);
}

#[cfg(unix)]
pub(super) fn without_console(_: &mut Command) {}

/// The shell that starts with the project; a fixed prompt keeps its temporary path out of captures.
#[cfg(windows)]
pub(super) fn set_shell(command: &mut Command, _: &Path) -> Result<()> {
    command.env("ComSpec", command_shell(&windows_folder()?));
    command.env("PROMPT", "$G");
    Ok(())
}

/// The shell that starts with the project: one without the tester's own set-up or prompt, which
/// would name them in captures.
#[cfg(unix)]
pub(super) fn set_shell(command: &mut Command, scratch: &Path) -> Result<()> {
    let home = scratch.join("home");
    fs::create_dir_all(&home)?;
    command.env("SHELL", "/bin/sh");
    command.env("PS1", ">");
    command.env("HOME", &home);
    for name in ["ENV", "BASH_ENV", "XDG_CONFIG_HOME", "XDG_DATA_HOME"] {
        command.env_remove(name);
    }
    command.env("LC_ALL", "C.UTF-8");
    Ok(())
}

#[cfg(windows)]
fn windows_folder() -> Result<PathBuf> {
    let system = std::env::var_os("SystemRoot").context("SystemRoot is required on Windows")?;
    Ok(PathBuf::from(system))
}

/// The shell batch files start their own commands with. Back slashes only: `cmd` reads a `/` in
/// `ComSpec` as a switch, so `npx.cmd`'s `FOR /F` then fails with "The syntax of the command is
/// incorrect." and no agent fetched through npx starts.
#[cfg(windows)]
fn command_shell(system: &Path) -> PathBuf {
    system.join("System32").join("cmd.exe")
}

/// The app's `PATH`: the stand-in agents, the system's own folders, the folder holding Git when they
/// don't, and the test's `extra` folders, nothing else.
pub(super) fn search_path(agents: PathBuf, extra: &[PathBuf]) -> Result<OsString> {
    let mut paths = vec![agents];
    paths.extend(system_folders()?);
    let git = if cfg!(windows) { "git.exe" } else { "git" };
    let path = std::env::var_os("PATH").context("PATH is set")?;
    let missing = !paths.iter().any(|path| path.join(git).is_file());
    // Homebrew's folder has the tester's `npx` beside its Git.
    if missing && let Some(git) = std::env::split_paths(&path).find(|path| path.join(git).is_file())
    {
        paths.push(git);
    }
    paths.extend(extra.iter().cloned());
    Ok(std::env::join_paths(paths)?)
}

#[cfg(windows)]
fn system_folders() -> Result<Vec<PathBuf>> {
    let system = windows_folder()?;
    Ok(vec![system.join("System32"), system])
}

#[cfg(unix)]
fn system_folders() -> Result<Vec<PathBuf>> {
    Ok(vec!["/usr/bin".into(), "/bin".into()])
}

#[cfg(all(test, windows))]
mod tests {
    use super::{command_shell, windows_folder};
    use std::{os::windows::process::CommandExt, process::Command};

    #[test]
    fn unit_command_shell_runs_a_batch_files_for_f_command() {
        let shell = command_shell(&windows_folder().unwrap());
        let output = Command::new(&shell)
            .env("ComSpec", &shell)
            // `raw_arg`: Rust's own quoting escapes `"` in a way `cmd` doesn't read.
            .raw_arg(r#"/D /C "for /F "delims=" %F in ('echo ran') do @echo %F""#)
            .output()
            .unwrap();
        assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "ran");
        assert!(
            output.stderr.is_empty(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
