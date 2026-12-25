/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/11 15:18:35.471132
+ Revised: 	2026/12/25 00:15:23.612817
*/

//! Starts the app under test on a made-up project in a scratch folder. The folder itself, and the
//! check that nothing in it names the user, are `privacy.rs`.

use anyhow::{Context, Result};
use std::{
    fs::{self, File},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};

mod project;
mod tools;

pub use project::create_fixture;
pub use tools::write_tool;

/// Names the Orin executable every rendered test starts, instead of the debug build `cargo test` builds.
pub const TEST_BINARY_ENV: &str = "ORIN_TEST_BINARY";
/// Where the app's account requests go unless a test names a stand-in: a port nothing listens on.
pub const UNREACHABLE_SERVICE: &str = "http://127.0.0.1:9";
/// The test driver's credential file, in the scratch folder.
pub const CREDENTIALS: &str = "credentials.json";
/// The scratch folder's stand-in of the cache folder's `account` folder.
pub const CACHE: &str = "cache";
/// The scratch folder's stand-in of the data folder's `chats` folder.
pub const CHATS: &str = "chats";

/// What a test changes about how Orin is started.
#[derive(Clone, Debug, Default)]
pub struct LaunchOptions {
    pub open_project: bool,
    pub agent_program: Option<PathBuf>,
    /// Extra environment, such as the updater's debug-build overrides.
    pub env: Vec<(String, String)>,
    /// Run this copy instead of the built binary (the updater replaces the file it runs from).
    pub executable: Option<PathBuf>,
    /// Start with `--chat`, which opens a chat window as Orin starts.
    pub chat_at_start: bool,
    /// Folders added to the end of the app's search path, such as Node.js's for a live agent.
    pub extra_path: Vec<PathBuf>,
}

pub fn launch(scratch: &Path, options: &LaunchOptions) -> Result<Child> {
    let fixture = create_fixture(scratch)?;
    let mut command = Command::new(executable(options));
    command
        .args(["--test-driver", "--settings"])
        .arg(scratch.join("settings.json"));
    if options.open_project {
        command.arg("--project").arg(fixture);
    }
    if options.chat_at_start {
        command.arg("--chat");
    }
    isolate(&mut command, scratch, &options.extra_path)?;
    if let Some(program) = &options.agent_program {
        command.env("ORIN_TEST_AGENT", program);
    }
    for (name, value) in &options.env {
        command.env(name, value);
    }
    command.stdin(Stdio::piped()).stdout(Stdio::piped());
    command.stderr(File::create(scratch.join("app.log"))?);
    tools::without_console(&mut command);
    command.spawn().context("launch native Orin test process")
}

/// The Orin to run: the test's own copy, else `ORIN_TEST_BINARY` (to run the rendered suite
/// against another build, such as the release binary the resource budgets
/// measure), else the debug build `cargo test` built.
fn executable(options: &LaunchOptions) -> PathBuf {
    options
        .executable
        .clone()
        .or_else(|| {
            std::env::var_os(TEST_BINARY_ENV)
                .map(|path| from_repository_root(Path::new(&path), &repository_root()))
        })
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_orin")))
}

/// The repository root: cargo runs a test from its own crate's folder, three levels below it.
fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// A relative `ORIN_TEST_BINARY` is read from the repository root, where the docs' commands run,
/// not from the test crate's folder that cargo starts the test in.
fn from_repository_root(path: &Path, root: &Path) -> PathBuf {
    if path.is_relative() {
        root.join(path)
    } else {
        path.to_path_buf()
    }
}

/// Keep the app's shell, agents, updater and log inside `scratch`, away from the real machine.
fn isolate(command: &mut Command, scratch: &Path, extra_path: &[PathBuf]) -> Result<()> {
    tools::set_shell(command, scratch)?;
    let agents = fake_codex(scratch)?;
    command.env("PATH", tools::search_path(agents, extra_path)?);
    command.env_remove("ORIN_TEST_AGENT");
    command.env_remove("ORIN_ACP_FIXTURE_MODE");
    // The updater only sees what a test asks for, and never writes to the real cache.
    for name in ["ORIN_RELEASE_TARGET", "ORIN_UPDATE_SOURCES"] {
        command.env_remove(name);
    }
    command.env("ORIN_UPDATE_DIR", scratch.join("updates"));
    // The log file stays in the scratch folder too, where the privacy test reads it.
    command.env("ORIN_LOG_DIR", scratch.join("logs"));
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?;
    command.env("TZ", where_it_is_ten(now.as_secs()));
    // Each shutdown step logs how long it took, so a quit that hangs names the step holding it.
    // A filter the runner set is kept.
    if std::env::var_os("ORIN_LOG").is_none() {
        command.env("ORIN_LOG", "orin=info,orin::exit=debug,warn");
    }
    // No test reaches a real account service: one that wants a service names its stand-in.
    command.env("ORIN_ACCOUNT_SERVICE", UNREACHABLE_SERVICE);
    // A sign-in is kept in the scratch folder, never in the user's credential store, so a test
    // that starts Orin again in the same folder finds it.
    command.env("ORIN_TEST_CREDENTIALS", scratch.join(CREDENTIALS));
    // And the account's picture in the scratch folder's cache, never the user's.
    command.env("ORIN_TEST_CACHE", scratch.join(CACHE));
    // Chats work in the scratch folder, never in the user's data folder.
    command.env("ORIN_TEST_CHATS", scratch.join(CHATS));
    // Nor is a real installation's registration read; a test that wants one names its own.
    command.env("ORIN_UPDATE_REGISTRATION", "Software\\Orin test none");
    Ok(())
}

/// The time zone, as POSIX writes one, where it is ten in the morning at `now`, in seconds since the
/// Unix epoch: a time in a picture then takes the same room whenever it is recorded or compared, and
/// no test runs over midnight.
fn where_it_is_ten(now: u64) -> String {
    const DAY: u64 = 24 * 60 * 60;
    const TEN: u64 = 10 * 60 * 60;
    let of_day = now % DAY;
    // POSIX counts what is added to the local time to get UTC.
    let sign = if of_day < TEN { "-" } else { "" };
    let apart = of_day.abs_diff(TEN);
    let (hours, minutes, seconds) = (apart / 3600, apart / 60 % 60, apart % 60);
    format!("<TEST>{sign}{hours}:{minutes:02}:{seconds:02}")
}

/// A stand-in `codex` CLI: signed out (signed in while `codex-signed-in` sits beside it), its
/// "login" and "logout" only print a marker, and "logout" removes that file, so the account page
/// and its sign-in and sign-out never reach a real agent or account. Returns its folder.
fn fake_codex(scratch: &Path) -> Result<PathBuf> {
    let agents = scratch.join("agent-bin");
    fs::create_dir_all(&agents)?;
    write_tool(
        &agents,
        "codex",
        concat!(
            "@echo off\r\n",
            "if \"%1 %2\"==\"login status\" if exist \"%~dp0codex-signed-in\" (echo Logged in using ChatGPT & exit /b 0)\r\n",
            "if \"%1 %2\"==\"login status\" (echo Not logged in & exit /b 1)\r\n",
            "if \"%1\"==\"logout\" (del \"%~dp0codex-signed-in\" & echo FAKE CODEX LOGOUT & exit /b 0)\r\n",
            "if \"%1\"==\"login\" (echo FAKE CODEX LOGIN & exit /b 0)\r\n",
            "exit /b 2\r\n",
        ),
        concat!(
            "here=$(dirname \"$0\")\n",
            "case \"$1 $2\" in\n",
            "'login status') [ -e \"$here/codex-signed-in\" ] && echo 'Logged in using ChatGPT' && exit 0\n",
            "  echo 'Not logged in'; exit 1 ;;\n",
            "'logout ') rm -f \"$here/codex-signed-in\"; echo 'FAKE CODEX LOGOUT' ;;\n",
            "'login ') echo 'FAKE CODEX LOGIN' ;;\n",
            "*) exit 2 ;;\n",
            "esac\n",
        ),
    )?;
    Ok(agents)
}

#[cfg(test)]
mod tests {
    use super::{from_repository_root, repository_root, where_it_is_ten};
    use std::path::Path;

    #[test]
    fn unit_the_tests_time_zone_has_ten_in_the_morning() {
        assert_eq!(where_it_is_ten(10 * 3600), "<TEST>0:00:00");
        // 23:30:15 in UTC is 13:30:15 later than ten, and 00:03 is 9:57 earlier.
        assert_eq!(where_it_is_ten(86_400 + 84_615), "<TEST>13:30:15");
        assert_eq!(where_it_is_ten(180), "<TEST>-9:57:00");
    }

    #[test]
    fn unit_relative_test_binary_is_read_from_the_repository_root() {
        let root = Path::new("C:/repo");
        assert_eq!(
            from_repository_root(Path::new("target/release/orin.exe"), root),
            root.join("target/release/orin.exe")
        );
        let absolute = if cfg!(windows) {
            Path::new("D:/builds/orin.exe")
        } else {
            Path::new("/builds/orin")
        };
        assert_eq!(from_repository_root(absolute, root), absolute);
    }

    #[test]
    fn unit_repository_root_holds_the_workspace_manifest() {
        assert!(repository_root().join("Cargo.lock").is_file());
    }
}
