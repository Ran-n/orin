// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/11 17:37:14.156451
//+ Revised: 	2026/11/25 19:51:00.986167
// -----------------------------------------------------------------------------

//! Finding and starting programs the way each system expects.

#[cfg(any(windows, test))]
mod expand;
#[cfg(windows)]
mod registry;
#[cfg(all(test, windows))]
mod tests;
mod tool_path;

pub use tool_path::{Discovery, tool_path};

use std::{
    env,
    ffi::{OsStr, OsString},
    path::{Path, PathBuf},
    process::Command,
};

#[cfg(windows)]
use anyhow::Context;
use anyhow::Result;

/// What Windows tries, in order, for a program named without an extension.
#[cfg(windows)]
const EXECUTABLE_EXTENSIONS: [&str; 4] = ["exe", "com", "cmd", "bat"];
/// Environment variables that carry a batch launcher's path and arguments past cmd.exe's parser.
#[cfg(windows)]
const LAUNCHER: &str = "ORIN_CLI_LAUNCHER";
#[cfg(windows)]
const ARGUMENTS: &str = "ORIN_CLI_ARGUMENTS";
/// Set, it keeps Windows' search for a program named without a path out of the current folder.
#[cfg(windows)]
const SEARCH_PATH_ONLY: &str = "NoDefaultCurrentDirectoryInExePath";

/// The form of a canonical path that child processes accept as a working directory.
///
/// On Windows, `canonicalize` returns verbatim paths (`\\?\C:\...`, `\\?\UNC\server\...`).
/// `cmd.exe` refuses them as a current directory and falls back to the Windows folder, and agent
/// adapters expect ordinary absolute paths, so the prefix is removed. Other platforms are unchanged.
pub fn native_path(path: &Path) -> PathBuf {
    #[cfg(windows)]
    if let Some(text) = path.to_str() {
        if let Some(share) = text.strip_prefix(r"\\?\UNC\") {
            return PathBuf::from(format!(r"\\{share}"));
        }
        if let Some(local) = text.strip_prefix(r"\\?\") {
            return PathBuf::from(local);
        }
    }
    path.to_owned()
}

pub fn resolve(program: &Path, path: Option<&OsStr>) -> Option<PathBuf> {
    if program.is_absolute() {
        return executable(program).then(|| program.to_owned());
    }
    env::split_paths(path?)
        .filter(|directory| directory.is_absolute())
        .find_map(|directory| {
            candidates(program)
                .into_iter()
                .map(|name| directory.join(name))
                .find(|path| executable(path))
        })
}

pub fn candidates(program: &Path) -> Vec<PathBuf> {
    #[cfg(windows)]
    {
        if program.extension().is_some() {
            return vec![program.to_owned()];
        }
        EXECUTABLE_EXTENSIONS
            .iter()
            .map(|extension| program.with_extension(extension))
            .collect()
    }
    #[cfg(unix)]
    {
        vec![program.to_owned()]
    }
}

pub fn executable(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        path.metadata()
            .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
    }
    #[cfg(windows)]
    {
        path.is_file()
    }
}

pub fn shell_program() -> PathBuf {
    #[cfg(windows)]
    {
        windows_separators(&env::var_os("ComSpec").unwrap_or_else(|| "cmd.exe".into()))
    }
    #[cfg(unix)]
    {
        env::var_os("SHELL")
            .map(PathBuf::from)
            .filter(|path| executable(path))
            .unwrap_or_else(|| "/bin/sh".into())
    }
}

/// cmd.exe parses its own unquoted program path, so `C:\Windows/System32/cmd.exe` would turn
/// `/System32/cmd.exe` into switches and exit with "The syntax of the command is incorrect."
#[cfg(windows)]
fn windows_separators(program: &OsStr) -> PathBuf {
    match program.to_str() {
        Some(text) => text.replace('/', "\\").into(),
        None => program.into(),
    }
}

/// The command that runs `program`: an agent, its adapter, or an account check.
///
/// On Windows neither it nor what it starts by bare name is looked for in the current folder: an
/// npm launcher calls `node`, and cmd.exe would otherwise run one the opened project holds.
pub fn command(program: &Path, args: &[OsString]) -> Result<Command> {
    #[cfg_attr(
        not(windows),
        expect(unused_mut, reason = "only Windows changes the environment below")
    )]
    let mut command = launcher(program, args)?;
    #[cfg(windows)]
    command.env(SEARCH_PATH_ONLY, "1");
    Ok(command)
}

/// The command for `program`, run through cmd.exe when Windows can't start it directly.
fn launcher(program: &Path, args: &[OsString]) -> Result<Command> {
    #[cfg(windows)]
    if is_batch(program) {
        let mut command = Command::new(command_interpreter()?);
        // cmd.exe has distinct argument rules; paths remain a quoted environment expansion.
        command.args(["/D", "/V:OFF", "/S", "/C"]);
        use std::os::windows::process::CommandExt;
        command.raw_arg("\"\"%ORIN_CLI_LAUNCHER%\" %ORIN_CLI_ARGUMENTS%\"");
        command.env(LAUNCHER, program);
        command.env(ARGUMENTS, batch_args(args)?);
        return Ok(command);
    }
    let mut command = Command::new(program);
    command.args(args);
    Ok(command)
}

/// The command that runs the developer's shell on a PTY.
///
/// Unlike [`command`], it leaves Windows' search of the current folder as it is: at a prompt of
/// their own, developers run `build.cmd` from the project folder by its bare name, and only what
/// they type there is run.
pub fn pty_command(program: &Path) -> Result<portable_pty::CommandBuilder> {
    #[cfg(windows)]
    if is_batch(program) {
        let mut command = portable_pty::CommandBuilder::new(command_interpreter()?);
        command.env(LAUNCHER, format!("\"{}\"", program.display()));
        command.args(["/D", "/V:OFF", "/C", "%ORIN_CLI_LAUNCHER%"]);
        return Ok(command);
    }
    Ok(portable_pty::CommandBuilder::new(program))
}

/// cmd.exe, which runs `.cmd` and `.bat` launchers.
#[cfg(windows)]
fn command_interpreter() -> Result<PathBuf> {
    resolve(&shell_program(), env::var_os("PATH").as_deref())
        .context("Windows command interpreter is unavailable.")
}

#[cfg(windows)]
fn is_batch(program: &Path) -> bool {
    program.extension().is_some_and(|extension| {
        extension.eq_ignore_ascii_case("cmd") || extension.eq_ignore_ascii_case("bat")
    })
}

/// The arguments a batch launcher may receive, joined, or an error naming the first that cmd.exe
/// would reinterpret.
#[cfg(windows)]
pub fn batch_args(args: &[OsString]) -> Result<String> {
    args.iter()
        .map(|argument| {
            let argument = argument
                .to_str()
                .context("Batch launcher arguments must be valid Unicode.")?;
            anyhow::ensure!(
                argument
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"-_./@".contains(&byte)),
                "Batch launcher argument contains unsupported characters."
            );
            Ok(argument)
        })
        .collect::<Result<Vec<_>>>()
        .map(|arguments| arguments.join(" "))
}
