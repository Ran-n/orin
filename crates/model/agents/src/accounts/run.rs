/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/16 12:25:37.499458
+ Revised: 	2026/12/10 00:35:22.350672
*/

//! Running an agent's CLI to ask for its sign-in status.

use super::{CliOutput, Environment};
use orin_process::{capture, launch};
use std::{ffi::OsString, path::Path, process::Command, time::Duration};

/// How long a status command may take before it is treated as unknown.
const STATUS_TIMEOUT: Duration = Duration::from_secs(20);
/// The most output a status command is read for.
const OUTPUT_LIMIT: u64 = 1 << 20;

pub(super) fn run(
    cli: &Path,
    args: &[&str],
    environment: &Environment,
) -> Result<CliOutput, String> {
    let mut command = prepare(cli, args, environment)?;
    let output = capture::output(&mut command, STATUS_TIMEOUT, OUTPUT_LIMIT).map_err(|error| {
        tracing::warn!(target: "orin::accounts", %error, "status command could not complete");
        "The status check could not finish. Try again after checking the CLI.".to_owned()
    })?;
    Ok(CliOutput {
        success: output.status.success(),
        stdout: decode(output.stdout)?,
        // Only read for words Orin looks for; a console's own code page must not hide the answer
        // the CLI printed on stdout.
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    })
}

fn prepare(cli: &Path, args: &[&str], environment: &Environment) -> Result<Command, String> {
    let args: Vec<OsString> = args.iter().map(OsString::from).collect();
    let mut command = launch::command(cli, &args).map_err(|error| {
        tracing::warn!(target: "orin::accounts", %error, "status command could not be prepared");
        "The status command could not be started.".to_owned()
    })?;
    if let Some(path) = &environment.path {
        command.env("PATH", path);
    }
    Ok(command)
}

fn decode(bytes: Vec<u8>) -> Result<String, String> {
    String::from_utf8(bytes).map_err(|_| {
        tracing::warn!(target: "orin::accounts", "status output was not valid text");
        "The status command returned unreadable text.".to_owned()
    })
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn regression_status_reader_does_not_wait_for_descendants_after_parent_exits() {
        // A status CLI can exit leaving a child holding its output pipe open.
        // The old reader join waited for that child instead of respecting the status deadline.
        let environment = Environment::current();
        let shell = launch::shell_program();
        let started = std::time::Instant::now();
        let output = run(
            &shell,
            &[
                "/D",
                "/C",
                "start /b ping.exe -n 5 127.0.0.1 & echo status-ready",
            ],
            &environment,
        )
        .unwrap();
        assert!(output.stdout.contains("status-ready"));
        assert!(started.elapsed() < Duration::from_secs(3));
    }
}

#[cfg(test)]
mod decoding {
    use super::decode;

    #[test]
    fn unit_status_output_is_read_as_text_or_refused_with_a_reason() {
        assert_eq!(decode(b"logged in".to_vec()), Ok("logged in".to_owned()));
        assert_eq!(
            decode(vec![0xff, 0xfe]),
            Err("The status command returned unreadable text.".to_owned())
        );
    }
}

#[cfg(test)]
mod failures {
    use super::*;
    use std::path::Path;

    fn no_path() -> Environment {
        Environment {
            path: None,
            home: None,
            gemini_api_key: false,
        }
    }

    #[test]
    fn unit_a_status_command_that_cannot_run_says_it_could_not_finish() {
        let error = run(Path::new("orin-no-such-status-cli"), &[], &no_path()).unwrap_err();
        assert_eq!(
            error,
            "The status check could not finish. Try again after checking the CLI."
        );
    }

    #[cfg(windows)]
    #[test]
    fn unit_a_batch_status_command_with_unsafe_arguments_is_refused_before_it_runs() {
        let error = run(Path::new("orin-status.cmd"), &["a%PATH%b"], &no_path()).unwrap_err();
        assert_eq!(error, "The status command could not be started.");
    }
}
