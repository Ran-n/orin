/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 16:35:20.205130
+ Revised: 	2026/12/10 00:19:55.967645
*/

//! How an agent's launch settings shape its command: the variables it starts with, and the
//! program it starts through.

use super::{Launch, NO_SUCH_PROGRAM};
use std::{ffi::OsString, path::PathBuf};

fn envs(command: &std::process::Command) -> Vec<(String, Option<String>)> {
    command
        .get_envs()
        .map(|(name, value)| {
            (
                name.to_string_lossy().into_owned(),
                value.map(|value| value.to_string_lossy().into_owned()),
            )
        })
        .collect()
}

fn this_program() -> PathBuf {
    std::env::current_exe().unwrap()
}

#[test]
fn unit_the_variables_reach_the_command() {
    let launch = Launch {
        env: vec![("ANTHROPIC_BASE_URL".into(), "http://proxy".into())],
        ..Launch::default()
    };
    let command = launch.command(&this_program(), &[]).unwrap();
    assert!(
        envs(&command).contains(&("ANTHROPIC_BASE_URL".into(), Some("http://proxy".into()))),
        "{:?}",
        envs(&command)
    );
}

#[test]
fn unit_the_wrapper_comes_first_with_the_adapter_and_its_arguments_after() {
    let adapter = PathBuf::from("adapter-program");
    let launch = Launch {
        wrapper: Some(this_program()),
        ..Launch::default()
    };
    let command = launch
        .command(&adapter, &[OsString::from("--acp")])
        .unwrap();
    assert_eq!(command.get_program(), this_program().as_os_str());
    let args: Vec<&std::ffi::OsStr> = command.get_args().collect();
    assert_eq!(args, ["adapter-program", "--acp"]);
}

#[test]
fn unit_a_missing_wrapper_fails_with_its_message() {
    let empty = tempfile::tempdir().unwrap();
    let launch = Launch {
        tool_path: Some(empty.path().as_os_str().to_owned()),
        wrapper: Some("no-such-wrapper-orin".into()),
        ..Launch::default()
    };
    let refusal = launch
        .command(&this_program(), &[])
        .expect_err("the wrapper isn't anywhere");
    let text = refusal.to_string();
    assert!(text.starts_with(NO_SUCH_PROGRAM), "{text}");
    assert!(text.contains("no-such-wrapper-orin"), "{text}");
}

#[test]
fn unit_path_is_the_tool_path_whatever_the_list_says() {
    let launch = Launch {
        tool_path: Some("C:/tools".into()),
        env: vec![("PATH".into(), "elsewhere".into())],
        wrapper: None,
    };
    let command = launch.command(&this_program(), &[]).unwrap();
    let paths: Vec<_> = envs(&command)
        .into_iter()
        .filter(|(name, _)| name.eq_ignore_ascii_case("PATH"))
        .collect();
    assert_eq!(paths, [("PATH".to_owned(), Some("C:/tools".to_owned()))]);
}

#[test]
fn unit_debug_never_shows_a_value() {
    let launch = Launch {
        env: vec![("API_KEY".into(), "secret-value".into())],
        ..Launch::default()
    };
    let shown = format!("{launch:?}");
    assert!(
        shown.contains("API_KEY") && !shown.contains("secret-value"),
        "{shown}"
    );
}
