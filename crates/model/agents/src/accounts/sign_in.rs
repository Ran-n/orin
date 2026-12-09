/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:37.564884
+ Revised: 	2026/12/02 16:35:23.425266
*/

//! The command lines that start an agent's own sign-in or sign-out in the Terminal column.

use crate::Provider;
use std::path::Path;

/// The command line that starts `provider`'s sign-in with the exact CLI that was checked, quoted
/// for the Terminal column's shell (cmd.exe on Windows, a POSIX shell elsewhere). Using the full
/// path means the shell can't pick a different copy from its own search path. What the CLI's own
/// launcher then calls by bare name is up to the developer's shell, whose search Orin leaves as it
/// is (see `launch::pty_command`).
///
/// `None` when the path can't be typed safely: on Windows, cmd.exe expands `%NAME%` even inside
/// quotes, so a path containing `%` could run something else.
pub fn sign_in_command_line(provider: Provider, cli: &Path) -> Option<String> {
    command_line(cli, provider.sign_in_args())
}

/// The command line that runs `provider`'s own sign-out, quoted as [`sign_in_command_line`];
/// `None` when the agent has no sign-out command or the path can't be typed safely.
pub fn sign_out_command_line(provider: Provider, cli: &Path) -> Option<String> {
    command_line(cli, provider.sign_out_args()?)
}

/// `cli` quoted, then `args`.
fn command_line(cli: &Path, args: &[&str]) -> Option<String> {
    let line = std::iter::once(quote(&cli.to_string_lossy())?)
        .chain(args.iter().map(|argument| (*argument).to_owned()))
        .collect::<Vec<_>>()
        .join(" ");
    Some(line)
}

#[cfg(windows)]
fn quote(path: &str) -> Option<String> {
    // Windows paths cannot contain quotes, so one pair keeps spaces and `&` literal for cmd.exe;
    // nothing keeps `%` literal at an interactive prompt.
    (!path.contains('%')).then(|| format!("\"{path}\""))
}

#[cfg(not(windows))]
fn quote(path: &str) -> Option<String> {
    Some(format!("'{}'", path.replace('\'', r"'\''")))
}
