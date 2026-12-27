/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/12 09:16:12.638044
+ Revised: 	2026/12/27 03:43:38.644150
*/

//! Agent sign-in status read from each agent's own CLI, using stand-in CLIs in a temporary folder.

use orin_agents::{
    Provider,
    accounts::{
        self, CliOutput, Environment, SignIn, claude_status, codex_status, gemini_status,
        sign_in_command_line, sign_out_command_line,
    },
};
use std::{fs, path::Path};
use tempfile::TempDir;

/// Write a stand-in CLI named `name` that prints `stdout` and exits with `code`.
fn fake_cli(folder: &Path, name: &str, stdout: &str, code: i32) {
    #[cfg(windows)]
    {
        let lines: String = stdout
            .lines()
            .map(|line| format!("echo {line}\r\n"))
            .collect();
        fs::write(
            folder.join(format!("{name}.cmd")),
            format!("@echo off\r\n{lines}exit /b {code}\r\n"),
        )
        .unwrap();
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let path = folder.join(name);
        fs::write(
            &path,
            // PATH deliberately contains only fixtures; use the shell's builtin, not `cat`.
            format!(
                "#!/bin/sh\nprintf '%s\\n' '{}'\nexit {code}\n",
                stdout.replace('\'', r"'\''")
            ),
        )
        .unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

fn environment(folder: &Path) -> Environment {
    Environment {
        path: Some(folder.as_os_str().to_owned()),
        home: Some(folder.to_owned()),
        gemini_api_key: false,
    }
}

#[test]
fn claude_status_reads_logged_in_and_the_account_email() {
    assert_eq!(
        claude_status(r#"{"loggedIn":true,"email":"me@example.com","authMethod":"claude.ai"}"#),
        SignIn::SignedIn(Some("me@example.com".into()))
    );
    assert_eq!(
        claude_status(r#"{"loggedIn":true,"authMethod":"api_key"}"#),
        SignIn::SignedIn(Some("api_key".into()))
    );
    assert_eq!(claude_status(r#"{"loggedIn":false}"#), SignIn::SignedOut);
    assert!(matches!(claude_status("not json"), SignIn::Unknown(_)));
    assert!(matches!(
        claude_status(r#"{"other":1}"#),
        SignIn::Unknown(_)
    ));
}

/// A status command that succeeded after printing `stdout` and `stderr`.
fn succeeded(stdout: &str, stderr: &str) -> CliOutput {
    CliOutput {
        success: true,
        stdout: stdout.into(),
        stderr: stderr.into(),
    }
}

/// A status command that failed after printing `stdout`.
fn failed(stdout: &str) -> CliOutput {
    CliOutput {
        success: false,
        stdout: stdout.into(),
        stderr: String::new(),
    }
}

/// A home folder at `home` and no Gemini API key in the environment.
fn without_key(home: Option<&Path>) -> Environment {
    Environment {
        path: None,
        home: home.map(Path::to_owned),
        gemini_api_key: false,
    }
}

/// A home folder at `home` and a Gemini API key in the environment.
fn with_key(home: &Path) -> Environment {
    Environment {
        gemini_api_key: true,
        ..without_key(Some(home))
    }
}

#[test]
fn codex_status_uses_the_exit_code_and_first_line() {
    assert_eq!(
        codex_status(&succeeded(
            "
  Logged in using ChatGPT
more",
            ""
        )),
        SignIn::SignedIn(Some("Logged in using ChatGPT".into()))
    );
    assert_eq!(
        codex_status(&succeeded("", "Logged in using an API key")),
        SignIn::SignedIn(Some("Logged in using an API key".into()))
    );
    assert_eq!(codex_status(&failed("Not logged in")), SignIn::SignedOut);
    let on_stderr = CliOutput {
        stderr: "error: NOT LOGGED IN".into(),
        ..failed("")
    };
    assert_eq!(codex_status(&on_stderr), SignIn::SignedOut);
}

#[test]
fn regression_a_codex_that_fails_for_another_reason_is_not_called_signed_out() {
    // A broken config.toml told a signed-in user to sign in again.
    for output in [failed("Error loading config.toml: invalid key"), failed("")] {
        let SignIn::Unknown(reason) = codex_status(&output) else {
            panic!("{output:?} says nothing about the sign-in");
        };
        assert!(
            reason.to_string().contains("codex login status"),
            "{reason}"
        );
    }
}

#[test]
fn gemini_status_checks_for_a_key_or_a_google_sign_in_without_reading_it() {
    let home = TempDir::new().unwrap();
    assert_eq!(
        gemini_status(&without_key(Some(home.path()))),
        SignIn::SignedOut
    );
    assert_eq!(
        gemini_status(&with_key(home.path())),
        SignIn::SignedIn(Some("API key".into()))
    );
    fs::create_dir_all(home.path().join(".gemini")).unwrap();
    fs::write(home.path().join(".gemini/oauth_creds.json"), "secret").unwrap();
    assert_eq!(
        gemini_status(&without_key(Some(home.path()))),
        SignIn::SignedIn(Some("Google account".into()))
    );
    assert!(matches!(
        gemini_status(&without_key(None)),
        SignIn::Unknown(_)
    ));
}

#[test]
fn missing_clis_are_reported_as_not_installed() {
    let empty = TempDir::new().unwrap();
    for account in accounts::check_all(&environment(empty.path())) {
        assert_eq!(account.sign_in, SignIn::NoCli, "{:?}", account.provider);
        assert!(account.cli.is_none());
    }
}

#[test]
fn installed_clis_are_asked_for_their_status() {
    let folder = TempDir::new().unwrap();
    fake_cli(
        folder.path(),
        "claude",
        r#"{"loggedIn":true,"email":"me@example.com"}"#,
        0,
    );
    fake_cli(folder.path(), "codex", "Not logged in", 1);
    fake_cli(folder.path(), "gemini", "", 0);
    let checked = accounts::check_all(&environment(folder.path()));
    let state = |provider: Provider| {
        checked
            .iter()
            .find(|account| account.provider == provider)
            .map(|account| account.sign_in.clone())
            .unwrap()
    };
    assert_eq!(
        state(Provider::Claude),
        SignIn::SignedIn(Some("me@example.com".into()))
    );
    assert_eq!(state(Provider::Codex), SignIn::SignedOut);
    assert_eq!(state(Provider::Gemini), SignIn::SignedOut);
    assert!(checked.iter().all(|account| account.cli.is_some()));
}

/// Write a stand-in `claude` that is signed in and prints a byte that isn't UTF-8 on stderr.
fn claude_with_unreadable_stderr(folder: &Path) {
    #[cfg(windows)]
    {
        fs::write(folder.join("status.json"), r#"{"loggedIn":true}"#).unwrap();
        fs::write(folder.join("noise.bin"), [0xff]).unwrap();
        fs::write(
            folder.join("claude.cmd"),
            "@type \"%~dp0noise.bin\" 1>&2\r\n@type \"%~dp0status.json\"\r\n",
        )
        .unwrap();
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let path = folder.join("claude");
        let script = "#!/bin/sh\nprintf '\\377' >&2\nprintf '%s' '{\"loggedIn\":true}'\n";
        fs::write(&path, script).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

#[test]
fn regression_a_warning_in_another_code_page_does_not_hide_the_status() {
    // stderr in a console's own code page used to make a good answer unreadable.
    let folder = TempDir::new().unwrap();
    claude_with_unreadable_stderr(folder.path());
    let account = accounts::check(Provider::Claude, &environment(folder.path()));
    assert_eq!(account.sign_in, SignIn::SignedIn(None));
}

#[test]
fn sign_in_runs_each_agents_own_login_through_the_checked_cli() {
    #[cfg(windows)]
    {
        let folder = Path::new(r"C:\Program Files\agents");
        assert_eq!(
            sign_in_command_line(Provider::Claude, &folder.join("claude.cmd")).unwrap(),
            r#""C:\Program Files\agents\claude.cmd" auth login"#
        );
        assert_eq!(
            sign_in_command_line(Provider::Codex, &folder.join("codex.cmd")).unwrap(),
            r#""C:\Program Files\agents\codex.cmd" login"#
        );
        assert_eq!(
            sign_in_command_line(Provider::Gemini, &folder.join("gemini.cmd")).unwrap(),
            r#""C:\Program Files\agents\gemini.cmd""#
        );
        // cmd.exe expands %NAME% even inside quotes, so such a path is never typed.
        assert_eq!(
            sign_in_command_line(Provider::Claude, Path::new(r"C:\%TEMP%\claude.cmd")),
            None
        );
    }
    #[cfg(unix)]
    {
        assert_eq!(
            sign_in_command_line(Provider::Claude, Path::new("/opt/my agents/claude")).unwrap(),
            "'/opt/my agents/claude' auth login"
        );
        assert_eq!(
            sign_in_command_line(Provider::Codex, Path::new("/tmp/it's/codex")).unwrap(),
            r"'/tmp/it'\''s/codex' login"
        );
    }
}

#[test]
fn sign_out_runs_each_agents_own_logout_quoted_as_the_sign_in() {
    let folder = Path::new("/opt/my agents");
    let claude = folder.join("claude");
    let quoted = sign_in_command_line(Provider::Claude, &claude).unwrap();
    let program = quoted.strip_suffix(" auth login").unwrap();
    assert_eq!(
        sign_out_command_line(Provider::Claude, &claude).unwrap(),
        format!("{program} auth logout")
    );
    let codex = folder.join("codex");
    let program = sign_in_command_line(Provider::Codex, &codex).unwrap();
    let program = program.strip_suffix(" login").unwrap();
    assert_eq!(
        sign_out_command_line(Provider::Codex, &codex).unwrap(),
        format!("{program} logout")
    );
    assert_eq!(
        sign_out_command_line(Provider::Gemini, &folder.join("gemini")),
        None
    );
}
